import { spawn } from "node:child_process";
import { join } from "node:path";
import { createInterface } from "node:readline";

const KEYS = {
  Enter: 0x0d, Shift: 0xa0, Ctrl: 0xa2, Alt: 0xa4, Escape: 0x1b, End: 0x23, Home: 0x24, Delete: 0x2e, Space: 0x20,
};
const keyCode = (name) => KEYS[name] ?? name.toUpperCase().charCodeAt(0);

export const powershell = (script, ...args) =>
  spawn("powershell.exe", ["-NoProfile", "-STA", "-ExecutionPolicy", "Bypass", "-File", join(import.meta.dirname, script), ...args], {
    stdio: ["pipe", "pipe", "inherit"],
  });

export class Desktop {
  #helper = powershell("desktop.ps1");
  #answers = createInterface({ input: this.#helper.stdout })[Symbol.asyncIterator]();

  async #ask(request) {
    this.#helper.stdin.write(`${JSON.stringify(request)}\n`);
    const { value } = await this.#answers.next();
    const answer = JSON.parse(value);
    if (!answer.ok) throw new Error(`${request.do}: ${answer.error}`);
    return answer.result;
  }

  /** `press("Ctrl+Shift+V")` holds the modifiers while the last key goes down and up. */
  press(combination) {
    const keys = combination.split("+").map(keyCode);
    const steps = [...keys.map((key) => ({ key, down: true })), ...keys.toReversed().map((key) => ({ key, down: false }))];
    return this.#ask({ do: "keys", steps });
  }

  async type(text) {
    for (const character of text) await this.press(character === " " ? "Space" : character);
  }

  click = ({ x, y }, { times = 1, hold = 40 } = {}) => this.#ask({ do: "click", x: Math.round(x), y: Math.round(y), times, hold });
  drag = (from, to) => this.#ask({ do: "drag", from, to });
  windowsOf = async (process) => (await this.#ask({ do: "windows", process })) ?? [];
  foreground = () => this.#ask({ do: "foreground" });
  windowAt = ({ x, y }) => this.#ask({ do: "windowAt", x: Math.round(x), y: Math.round(y) });
  focused = () => this.#ask({ do: "focused" });
  workArea = () => this.#ask({ do: "workArea" });
  screenshot = (path) => this.#ask({ do: "screenshot", path });
  copyText = (text) => this.#ask({ do: "copyText", text });
  copySecret = (text) => this.#ask({ do: "copySecret", text });
  copyFile = (path) => this.#ask({ do: "copyFile", path });
  copyImage = () => this.#ask({ do: "copyImage" });
  copiedFiles = async () => [await this.#ask({ do: "copiedFiles" })].flat();
  copiedText = () => this.#ask({ do: "copiedText" });
  close = () => this.#helper.stdin.end();
}
