// Installs an older test build, offers it a tampered update and then the real one.
import { createServer } from "node:http";
import { readFileSync } from "node:fs";
import { allowDebuggingAfterUpdate, connect, install, launch, processIds, until } from "./app.mjs";
import { check, finish, step } from "./report.mjs";

const PORT = 8765;
const { oldInstaller, newInstaller, newVersion } = JSON.parse(readFileSync("e2e-results/update-pair.json", "utf8"));
const genuine = readFileSync(newInstaller);
const signature = readFileSync(`${newInstaller}.sig`, "utf8");
const tampered = Buffer.from(genuine);
tampered[tampered.length - 100] ^= 1;

let offered = tampered;
let announced = newVersion;
const server = createServer((request, response) => {
  if (request.url === "/setup.exe") return response.end(offered);
  const platforms = { "windows-x86_64": { signature, url: `http://127.0.0.1:${PORT}/setup.exe` } };
  response.end(JSON.stringify({ version: announced, notes: "### Added\n\n- A test update.", platforms }));
}).listen(PORT, "127.0.0.1");

let app;
let firstProcess;

const tryToInstall = async () => {
  await app.main.evaluate(`window.__TAURI_INTERNALS__.invoke("updates_check")`);
  return app.main.evaluate(`window.__TAURI_INTERNALS__.invoke("updates_install").then(() => "installed", (error) => error.code)`);
};

await step("installs the older version", async () => {
  allowDebuggingAfterUpdate();
  await install(oldInstaller);
  launch();
  app = await connect();
  await app.main.invoke("preferences_update", { patch: { onboarded: true, checkForUpdates: true } });
  firstProcess = processIds()[0];
});

await step("refuses an update that was changed on the way", async () => {
  const outcome = await tryToInstall();
  check(outcome === "updateInstallFailed", outcome);
  check(processIds()[0] === firstProcess, "DevKit restarted");
});

await step("refuses an old package announced as a newer version", async () => {
  offered = genuine;
  announced = "9.9.9";
  const outcome = await tryToInstall();
  check(outcome === "updateInstallFailed", outcome);
});

await step("installs the genuine update and starts again with the same settings", async () => {
  announced = newVersion;
  await app.main.evaluate(`window.__TAURI_INTERNALS__.invoke("updates_check")`);
  app.main.invoke("updates_install").catch(() => undefined);
  await until("the old version to quit", () => !processIds().includes(firstProcess), 60_000);
  await until("the new version", () => processIds().length === 1, 60_000);
  app = await connect();
  const version = await app.main.invoke("plugin:app|version");
  check(version === newVersion, `running ${version}`);
  const { onboarded } = await app.main.invoke("preferences_get");
  check(onboarded, "the settings are gone");
});

server.close();
finish();
