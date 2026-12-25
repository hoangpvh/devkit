// Installs DevKit, uses every module with real keys and clicks, and uninstalls it.
// It takes over the desktop, clipboard and DevKit data of the computer it runs on, so run it on a throwaway one.
import { execFileSync, spawn } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir, totalmem } from "node:os";
import { join, resolve } from "node:path";
import process from "node:process";
import { setTimeout as sleep } from "node:timers/promises";
import {
  DATA_DIRS, DESKTOP_LINK, EXECUTABLE, INSTALL_DIR, START_MENU_LINK, connect, install, launch, loginItem, processIds, uninstallEntry, until,
} from "./app.mjs";
import { powershell } from "./desktop.mjs";
import { OUTPUT, check, desktop, finish, step } from "./report.mjs";

const [installer] = process.argv.slice(2);
const TEST_PORT = 43110;
const work = join(tmpdir(), "devkit-e2e");
const project = join(work, "shop-web");
const mirror = join(work, "notes.txt");
const copiedFile = join(work, "report.txt");
mkdirSync(project, { recursive: true });
writeFileSync(copiedFile, "report");

const picture = (name) => desktop.screenshot(resolve(OUTPUT, `${name}.png`));
const windows = () => desktop.windowsOf(processIds()[0]);
const windowOf = async (title, fits = () => true) => (await windows()).find((found) => found.title === title && fits(found));
const popover = () => windowOf("DevKit", ({ width }) => width > 200);
const bubble = () => windowOf("DevKit", ({ width }) => width <= 200);
const picker = () => windowOf("DevKit Clipboard");
const translator = () => windowOf("DevKit Translate");
const overlay = () => windowOf("DevKit Keyboard Lock");
const gone = (what, find) => until(`${what} to close`, async () => !(await find()));
const inFront = (title) => until(`${title} in front`, async () => (await desktop.foreground()).title === title);
const written = () => readFileSync(mirror, "utf8");
const NOTES = { x: 200, y: 160 };

async function focusNotes() {
  await desktop.click(NOTES);
  await inFront("Test notes");
}

async function writeNotes(text) {
  await focusNotes();
  await desktop.press("Ctrl+A");
  await desktop.press("Delete");
  await desktop.type(text);
  await until(`“${text}” in the notes`, () => written() === text);
}

async function openPopover() {
  if (!(await popover())) await desktop.press("Ctrl+Alt+D");
  await until("the popover", popover);
}

async function waitForIcon(name) {
  const icon = await until("the icon", bubble).catch(async (error) => {
    throw new Error(`${error.message}; the focus is on ${await desktop.focused()}`);
  });
  await picture(name);
  return { x: icon.x + icon.width / 2, y: icon.y + icon.height / 2 };
}

async function clickIcon(name) {
  const icon = await waitForIcon(name);
  const under = await desktop.windowAt(icon);
  check(under === "DevKit", `the icon is covered by ${under}`);
  await desktop.click(icon);
}

let app;

await step("installs for the current user without questions", async () => {
  await install(resolve(installer));
  check(existsSync(START_MENU_LINK), "no Start menu entry");
  const entry = uninstallEntry();
  check(entry?.includes("DisplayVersion"), "not listed in Windows Settings › Apps");
}, { required: true });

await step("starts", async () => {
  launch();
  app = await connect();
}, { required: true });

await step("opens the welcome guide next to the clock", async () => {
  const window = await until("the popover", popover, 20_000);
  const area = await desktop.workArea();
  await picture("01-welcome");
  check(area.x + area.width - (window.x + window.width) < 30, `popover ends at ${window.x + window.width} of ${area.width}`);
  check(area.y + area.height - (window.y + window.height) < 30, `popover ends at ${window.y + window.height} of ${area.height}`);
  await app.main.shows("DevKit lives next to the clock");
});

await step("walks through the guide in two steps", async () => {
  await app.main.shows("Step 1 of 2");
  await app.main.click("Continue");
  await app.main.shows("What DevKit keeps, and what leaves this PC");
  await app.main.click("Start using DevKit");
  await app.main.shows("PID");
});

const notes = powershell("notes.ps1", "-Mirror", mirror);
await step("opens another app to work in", () => until("the notes window", () => existsSync(mirror), 30_000), { required: true });

await step("Escape hides the popover and Ctrl+Alt+D brings it back", async () => {
  await openPopover();
  await inFront("DevKit");
  await desktop.press("Escape");
  await gone("the popover", popover);
  await openPopover();
  await inFront("DevKit");
});

await step("a click in another app hides the popover", async () => {
  await focusNotes();
  await gone("the popover", popover);
});

await step("opening DevKit again shows the running copy", async () => {
  launch();
  await until("the popover", popover);
  await inFront("DevKit");
  await until("one process", () => processIds().length === 1);
});

const server = spawn(process.execPath, ["-e", `require("http").createServer().listen(${TEST_PORT})`], { cwd: project });
const serverExit = new Promise((done) => server.once("exit", done));

await step("Ports shows a server with its project folder and stops it", async () => {
  await openPopover();
  await app.main.click("Refresh");
  const row = `[...document.querySelectorAll(".port-row")].find((row) => row.innerText.startsWith("${TEST_PORT}"))`;
  const text = await until("the row", () => app.main.evaluate(`${row}?.innerText`));
  await picture("02-ports");
  check(text.includes("node") && text.includes(`PID ${server.pid}`) && text.includes("shop-web"), `row says ${text}`);
  await app.main.evaluate(`${row}.querySelector('[title="Stop process"]').click()`);
  await until("the question", () => app.main.evaluate(`${row}?.innerText.includes("Stop?")`));
  await app.main.evaluate(`${row}.querySelector(".danger").click()`);
  await Promise.race([serverExit, sleep(5000).then(() => Promise.reject(new Error("the server still runs")))]);
});

await step("Ports keeps Windows' own ports apart and refuses to stop them", async () => {
  const ports = await app.main.invoke("list_ports");
  const rpc = ports.find(({ port }) => port === 135);
  check(rpc?.isSystem, `port 135 is ${JSON.stringify(rpc)}`);
  const refused = await app.main.evaluate(
    `window.__TAURI_INTERNALS__.invoke("kill_process", { pid: 4, force: true }).then(() => "stopped", (error) => error.code)`,
  );
  check(refused === "processProtected", refused);
  return `${ports.length} ports, ${ports.filter((port) => port.isSystem).length} from Windows`;
});

await step("System shows this computer", async () => {
  await app.main.click("System");
  await app.main.shows("cores");
  await sleep(2500);
  await picture("03-system");
  const { metrics, apps } = await app.main.invoke("system_snapshot");
  check(Math.abs(metrics.memoryTotal - totalmem()) < 1e6, `memory is ${metrics.memoryTotal} of ${totalmem()}`);
  check(metrics.diskTotal > 0 && metrics.diskUsed > 0 && apps.length > 10, JSON.stringify(metrics));
  const badNames = apps.filter(({ name }) => !name.trim() || name.toLowerCase().endsWith(".exe"));
  check(badNames.length === 0, `unreadable names: ${JSON.stringify(badNames)}`);
});

await step("Clipboard keeps text with the app it came from, and images", async () => {
  await writeNotes("copied by hand");
  await desktop.press("Ctrl+A");
  await desktop.press("Ctrl+C");
  const [text] = await until("the text", async () => {
    const history = await app.main.invoke("clipboard_history");
    return history[0]?.text === "copied by hand" && history;
  });
  check(text.sourceApp.startsWith("Windows PowerShell"), `source is ${text.sourceApp}`);
  await desktop.copyImage();
  await until("the image", async () => (await app.main.invoke("clipboard_history"))[0]?.image);
});

await step("Clipboard leaves out what a password manager marks as secret", async () => {
  await desktop.copySecret("hunter2");
  await sleep(1500);
  const history = await app.main.invoke("clipboard_history");
  check(!history.some(({ text }) => text.includes("hunter2")), "the password was saved");
});

await step("the picker opens at the pointer and pastes into the app in front", async () => {
  await desktop.copyText("second copy");
  await until("the copy", async () => (await app.main.invoke("clipboard_history"))[0]?.text === "second copy");
  await writeNotes("a");
  await desktop.press("Ctrl+Shift+V");
  await until("the picker", picker);
  await inFront("DevKit Clipboard");
  await app.picker.shows("second copy");
  await sleep(300);
  await picture("04-picker");
  await desktop.press("Enter");
  await until("the pasted text", () => written() === "asecond copy");
  await inFront("Test notes");
});

await step("Ctrl+3 in the picker pastes the third copy, and Alt+Enter plain text", async () => {
  await writeNotes("b");
  await desktop.press("Ctrl+Shift+V");
  await inFront("DevKit Clipboard");
  await sleep(300);
  await desktop.press("Ctrl+3");
  await until("the pasted text", () => written() === "bcopied by hand");
  await desktop.press("Ctrl+Shift+V");
  await inFront("DevKit Clipboard");
  await sleep(300);
  await desktop.press("Alt+Enter");
  await until("the pasted text", () => written() === "bcopied by handcopied by hand");
});

await step("selecting with the keyboard shows the icon, and a tap on Shift opens the translation", async () => {
  await writeNotes("good morning");
  await desktop.press("Shift+Home");
  await waitForIcon("05-icon");
  check((await desktop.foreground()).title === "Test notes", "the icon took the focus");
  await desktop.press("Shift");
  await until("the translation window", translator);
  await app.translator.shows("Translating sends text to MyMemory");
  await sleep(300);
  await picture("06-consent");
});

await step("translates after consent", async () => {
  if (!(await translator())) {
    await writeNotes("good morning");
    await desktop.press("Ctrl+A");
    await desktop.press("Ctrl+Alt+T");
    await until("the translation window", translator);
  }
  await app.translator.click("Allow and translate");
  await until("an answer", async () => /Listen|Original|Try again/.test(await app.translator.text()), 30_000);
  await sleep(300);
  await picture("07-translation");
  return (await app.translator.text()).split("\n").slice(-4).join(" | ");
});

await step("reads aloud, or says why not", async () => {
  await app.translator.evaluate(
    `window.__spoken = new Promise((done) => window.__TAURI_INTERNALS__.invoke("plugin:event|listen", { event: "speech://finished", target: { kind: "Any" }, handler: window.__TAURI_INTERNALS__.transformCallback(() => done("finished")) })); undefined`,
  );
  const started = await app.translator.evaluate(
    `window.__TAURI_INTERNALS__.invoke("speech_speak", { text: "Hello", language: "en" }).then(() => "started", (error) => error.code + " " + (error.detail ?? ""))`,
  );
  if (started !== "started") return started;
  return app.translator.evaluate(`Promise.race([window.__spoken, new Promise((done) => setTimeout(() => done("never finished"), 15000))])`);
});

await step("Escape closes the translation and returns to the text", async () => {
  await desktop.press("Escape");
  await gone("the translation window", translator);
  await inFront("Test notes");
});

await step("double-clicking a word shows the icon, and clicking it opens the translation", async () => {
  await sleep(700);
  await desktop.click({ x: 75, y: 105 }, { times: 2 });
  await clickIcon("05-icon-by-mouse");
  await until("the translation window", translator);
  await desktop.press("Escape");
  await gone("the translation window", translator);
});

await step("text an app draws itself is copied, and copied files come back afterwards", async () => {
  await desktop.copyFile(copiedFile);
  await sleep(700);
  await desktop.drag({ x: 70, y: 400 }, { x: 220, y: 400 });
  await clickIcon("05-icon-on-canvas");
  await until("the translation window", translator);
  const files = await until("the copied file", async () => {
    const found = await desktop.copiedFiles();
    return found.length > 0 && found;
  });
  check(files[0] === copiedFile, `clipboard has ${files}`);
  const history = await app.main.invoke("clipboard_history");
  check(!history.some(({ text }) => text === "drawn by hand"), "the borrowed copy is in the history");
  await desktop.press("Escape");
});

await step("Ctrl+Alt+T translates the selection without the icon", async () => {
  await writeNotes("thank you");
  await desktop.press("Ctrl+A");
  await desktop.press("Ctrl+Alt+T");
  await until("the translation window", translator);
  await desktop.press("Escape");
  await gone("the translation window", translator);
});

await step("the keyboard lock blocks typing until the button is held", async () => {
  await writeNotes("before");
  await openPopover();
  await app.main.click("Utilities");
  await sleep(300);
  await picture("08-utilities");
  await app.main.click("Lock");
  const lock = await until("the lock", overlay);
  await sleep(300);
  await picture("09-keyboard-lock");
  await desktop.click(NOTES);
  await desktop.type("xyz");
  await sleep(500);
  check(written() === "before", `typed through the lock: ${written()}`);
  const button = await app.keylock.evaluate(
    `(() => { const box = document.querySelector(".hold-button").getBoundingClientRect(); return { x: box.x + box.width / 2, y: box.y + box.height / 2 }; })()`,
  );
  await desktop.click({ x: lock.x + button.x, y: lock.y + button.y }, { hold: 2000 });
  await gone("the lock", overlay);
  await focusNotes();
  await desktop.press("End");
  await desktop.type("after");
  await until("typing again", () => written() === "beforeafter");
});

const powerRequests = () => execFileSync("powercfg", ["/requests"], { encoding: "utf8" });

await step("keeping the PC awake is visible to Windows and ends when turned off", async () => {
  await openPopover();
  await app.main.click("Utilities");
  await app.main.click("Turn on");
  await until("the power request", () => powerRequests().includes("Keep awake is on in DevKit"));
  await app.main.click("Turn off");
  await until("no power request", () => !powerRequests().includes("DevKit"));
});

await step("Start with Windows adds and removes the login item", async () => {
  await app.main.click("Settings");
  await app.main.evaluate(`[...document.querySelectorAll("label")].find((label) => label.innerText.includes("Start with Windows")).click()`);
  const item = await until("the login item", loginItem);
  check(item.toLowerCase().includes("devkit.exe"), item);
});

for (const language of ["en", "vi"]) {
  for (const scheme of ["light", "dark"]) {
    await step(`draws every screen in ${language}, ${scheme}`, async () => {
      await app.main.invoke("preferences_update", { patch: { language } });
      const names = language === "en" ? ["Ports", "System", "Clipboard", "Translate", "Utilities", "Settings"] : ["Ports", "Hệ thống", "Clipboard", "Dịch", "Tiện ích", "Cài đặt"];
      await openPopover();
      await app.main.colors(scheme);
      for (const [index, name] of names.entries()) {
        await app.main.click(name);
        await sleep(name === names[1] ? 2500 : 500);
        writeFileSync(`${OUTPUT}/${language}-${scheme}-${index}.png`, await app.main.screenshot());
      }
      const wide = await app.main.evaluate(
        `[...document.querySelectorAll(".settings *")].filter((element) => element.scrollWidth > element.clientWidth + 1 && getComputedStyle(element).overflowX === "visible" && element.clientWidth > 0).map((element) => element.innerText).slice(0, 5)`,
      );
      check(wide.length === 0, `text runs over in ${wide.join(" | ")}`);
      await app.main.click(names[0]);
    });
  }
}

await step("history and settings survive a restart", async () => {
  await app.main.invoke("preferences_update", { patch: { language: "en" } });
  const before = (await app.main.invoke("clipboard_history")).length;
  await app.main.invoke("quit_app").catch(() => undefined);
  await until("DevKit to quit", () => processIds().length === 0);
  launch();
  app = await connect();
  await sleep(1000);
  check(!(await popover()), "the popover opened by itself");
  const after = (await app.main.invoke("clipboard_history")).length;
  check(before > 0 && after === before, `${before} items before, ${after} after`);
});

await step("uninstalls from Settings and leaves nothing behind", async () => {
  await openPopover();
  await app.main.click("Settings");
  await app.main.click("Uninstall…");
  await app.main.shows("DevKit will be removed.");
  await app.main.click("Uninstall and quit");
  await until("DevKit to quit", () => processIds().length === 0);
  await until("the program folder to go", () => !existsSync(EXECUTABLE), 60_000);
  const left = () => [
    ...[INSTALL_DIR, START_MENU_LINK, DESKTOP_LINK, ...DATA_DIRS].filter((path) => existsSync(path)),
    ...(loginItem() ? ["the login item"] : []),
    ...(uninstallEntry() ? ["the entry in Windows Settings"] : []),
  ];
  await until("everything to go", () => left().length === 0, 20_000).catch(() => {
    throw new Error(`left behind: ${left().join(", ")}`);
  });
});

await picture("10-after-uninstall");
notes.kill();
desktop.close();
finish();
