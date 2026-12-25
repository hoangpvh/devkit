// Builds two versions that trust a throwaway key and look for updates on this computer.
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import process from "node:process";

const OLD_VERSION = "0.9.0";
const NEW_VERSION = "0.9.1";
const output = resolve("e2e-results");
mkdirSync(output, { recursive: true });

// These builds only have to update, so they skip the optimization that makes the released one slow to build.
const quickBuild = { CARGO_PROFILE_RELEASE_LTO: "off", CARGO_PROFILE_RELEASE_CODEGEN_UNITS: "16", CARGO_PROFILE_RELEASE_OPT_LEVEL: "1" };
const pnpm = (...args) =>
  execFileSync("pnpm", args, { stdio: "inherit", shell: true, env: { ...process.env, ...quickBuild, ...signing } });

const key = join(mkdtempSync(join(tmpdir(), "devkit-update-")), "test.key");
let signing = {};
pnpm("tauri", "signer", "generate", "--ci", "--password", "throwaway", "--write-keys", key);
signing = { TAURI_SIGNING_PRIVATE_KEY: key, TAURI_SIGNING_PRIVATE_KEY_PASSWORD: "throwaway" };

function build(version) {
  const config = join(output, `${version}.json`);
  const updater = {
    pubkey: readFileSync(`${key}.pub`, "utf8"),
    endpoints: ["http://127.0.0.1:8765/latest.json"],
    dangerousInsecureTransportProtocol: true,
  };
  writeFileSync(config, JSON.stringify({ version, bundle: { createUpdaterArtifacts: true }, plugins: { updater } }));
  pnpm("tauri", "build", "--config", config);
  const name = `DevKit_${version}_x64-setup.exe`;
  for (const file of [name, `${name}.sig`]) {
    copyFileSync(join("src-tauri/target/release/bundle/nsis", file), join(output, file));
  }
  return join(output, name);
}

const pair = { oldInstaller: build(OLD_VERSION), newInstaller: build(NEW_VERSION), newVersion: NEW_VERSION };
writeFileSync(join(output, "update-pair.json"), JSON.stringify(pair));
