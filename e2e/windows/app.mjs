import { execFileSync, spawn } from "node:child_process";
import { existsSync, openSync, readFileSync } from "node:fs";
import { join } from "node:path";
import process from "node:process";
import { setTimeout as sleep } from "node:timers/promises";

const DEBUG_PORT = 9222;
const DEBUG_ARGUMENT = `--remote-debugging-port=${DEBUG_PORT}`;
const WEBVIEW_POLICY = "HKLM\\Software\\Policies\\Microsoft\\Edge\\WebView2\\AdditionalBrowserArguments";
const APP_OUTPUT = "e2e-results/devkit-output.txt";
const LABELS = ["main", "picker", "translator", "bubble", "keylock"];

export const INSTALL_DIR = join(process.env.LOCALAPPDATA, "DevKit");
export const DATA_DIRS = [process.env.APPDATA, process.env.LOCALAPPDATA].map((root) => join(root, "com.phamhoang.devkit"));
export const EXECUTABLE = join(INSTALL_DIR, "devkit.exe");
export const START_MENU_LINK = join(process.env.APPDATA, "Microsoft/Windows/Start Menu/Programs/DevKit.lnk");
export const DESKTOP_LINK = join(process.env.USERPROFILE, "Desktop/DevKit.lnk");
const RUN_KEY = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const UNINSTALL_KEY = "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\DevKit";

/** Waits until `probe` returns something truthy, and names what it waited for when it never does. */
export async function until(what, probe, timeout = 10_000) {
  const deadline = Date.now() + timeout;
  let last;
  while (Date.now() < deadline) {
    try {
      const value = await probe();
      if (value) return value;
      last = value;
    } catch (error) {
      last = error;
    }
    await sleep(100);
  }
  throw new Error(`waited ${timeout / 1000} s for ${what}${last instanceof Error ? `: ${last.message}` : ""}`);
}

function registry(key, name) {
  try {
    return execFileSync("reg", ["query", key, ...(name ? ["/v", name] : [])], { encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] });
  } catch {
    return null;
  }
}

/** The login item belongs to the user, or to the whole PC when DevKit runs as administrator, as in CI. */
export const loginItem = () => registry(`HKCU\\${RUN_KEY}`, "DevKit") ?? registry(`HKLM\\${RUN_KEY}`, "DevKit");
export const uninstallEntry = () => registry(UNINSTALL_KEY);

export const processIds = () =>
  execFileSync("tasklist", ["/FI", "IMAGENAME eq devkit.exe", "/FO", "CSV", "/NH"], { encoding: "utf8" })
    .split("\n")
    .map((line) => Number(line.split('","')[1]))
    .filter(Boolean);

export async function install(installer) {
  execFileSync(installer, ["/S"], { stdio: "inherit" });
  await until("the installed program", () => existsSync(EXECUTABLE), 60_000);
}

/** WebView2 ignores the environment of an app that runs as administrator, as every app does in CI, but not this policy. */
export function allowDebugging() {
  try {
    execFileSync("reg", ["add", WEBVIEW_POLICY, "/v", "devkit.exe", "/d", DEBUG_ARGUMENT, "/f"], { stdio: "ignore" });
  } catch {
    console.log("not running as administrator, so only the environment allows debugging");
  }
}

function stopAllowingDebugging() {
  try {
    execFileSync("reg", ["delete", WEBVIEW_POLICY, "/v", "devkit.exe", "/f"], { stdio: "ignore" });
  } catch {
    return;
  }
}

export function launch() {
  allowDebugging();
  const output = openSync(APP_OUTPUT, "a");
  const child = spawn(EXECUTABLE, {
    detached: true,
    stdio: ["ignore", output, output],
    env: { ...process.env, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: DEBUG_ARGUMENT },
  });
  child.unref();
}

/** One DevKit window, driven through the debugging port of its web view. */
class Page {
  #socket;
  #lastId = 0;
  #waiting = new Map();

  static async connect(target) {
    const page = new Page();
    page.#socket = new WebSocket(target.webSocketDebuggerUrl);
    await new Promise((resolve, reject) => {
      page.#socket.addEventListener("open", resolve, { once: true });
      page.#socket.addEventListener("error", () => reject(new Error("no debugging connection")), { once: true });
    });
    page.#socket.addEventListener("message", ({ data }) => {
      const { id, result, error } = JSON.parse(data);
      const waiting = page.#waiting.get(id);
      page.#waiting.delete(id);
      if (error) waiting?.reject(new Error(error.message));
      else waiting?.resolve(result);
    });
    page.#socket.addEventListener("close", () => {
      for (const { reject } of page.#waiting.values()) reject(new Error("DevKit closed"));
    });
    return page;
  }

  send(method, params = {}) {
    const id = ++this.#lastId;
    this.#socket.send(JSON.stringify({ id, method, params }));
    return new Promise((resolve, reject) => this.#waiting.set(id, { resolve, reject }));
  }

  async evaluate(expression) {
    const { result, exceptionDetails } = await this.send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
    if (exceptionDetails) throw new Error(exceptionDetails.exception?.description ?? exceptionDetails.text);
    return result.value;
  }

  invoke = (command, args = {}) =>
    this.evaluate(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`);
  text = () => this.evaluate("document.body.innerText");
  shows = (text, timeout) => until(`“${text}”`, async () => (await this.text()).includes(text), timeout);

  /** Clicks what a person would find under this name: its text, tooltip or label. */
  async click(name, within = "body") {
    const found = `[...document.querySelector(${JSON.stringify(within)}).querySelectorAll("button, [role=switch], label")]
      .find((element) => [element.textContent.trim(), element.title, element.ariaLabel].some((text) => text && (text === ${JSON.stringify(name)} || text.startsWith(${JSON.stringify(`${name}:`)}))))`;
    await until(`the button “${name}”`, () => this.evaluate(`Boolean(${found})`));
    await this.evaluate(`${found}.click()`);
  }

  async screenshot() {
    return Buffer.from((await this.send("Page.captureScreenshot")).data, "base64");
  }

  colors = (scheme) =>
    this.send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: scheme }] });
  close = () => this.#socket.close();
}

export async function connect() {
  const targets = await until(
    "all DevKit windows",
    async () => {
      const list = await (await fetch(`http://127.0.0.1:${DEBUG_PORT}/json/list`)).json();
      const pages = list.filter((target) => target.type === "page");
      return pages.length >= LABELS.length && pages;
    },
    60_000,
  ).catch((error) => {
    const said = existsSync(APP_OUTPUT) ? readFileSync(APP_OUTPUT, "utf8").trim() : "";
    throw new Error(`${error.message}. DevKit processes: ${processIds().join(", ") || "none"}. DevKit said: ${said || "nothing"}`);
  });
  stopAllowingDebugging();
  const pages = {};
  for (const target of targets) {
    const page = await Page.connect(target);
    const label = await until("a page to load", () => page.evaluate("window.__TAURI_INTERNALS__?.metadata.currentWindow.label"));
    pages[label] = page;
  }
  await until("the interface", async () => (await pages.main.text()).trim());
  return pages;
}
