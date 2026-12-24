import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { cpSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join, resolve } from "node:path";
import process from "node:process";
import { parseArgs } from "node:util";

const UPDATER_PLATFORM = "darwin-aarch64";
const LOCAL_IDENTITY = "DevKit Local";
const LICENSES = "src-tauri/resources/THIRD-PARTY-LICENSES.txt";

const { values: options } = parseArgs({
  options: { config: { type: "string" }, "skip-checks": { type: "boolean", default: false } },
});
const rehearsal = Boolean(options.config);

const run = (command, args, env = {}) =>
  execFileSync(command, args, { stdio: "inherit", env: { ...process.env, ...env } });
const read = (command, args) =>
  execFileSync(command, args, { encoding: "utf8", stdio: ["ignore", "pipe", "pipe"], maxBuffer: 64 * 1024 * 1024 }).trim();

function fail(message) {
  console.error(`\nRelease stopped: ${message}`);
  process.exit(1);
}

function mergedConfig() {
  const base = JSON.parse(readFileSync("src-tauri/tauri.conf.json", "utf8"));
  const override = rehearsal ? JSON.parse(readFileSync(options.config, "utf8")) : {};
  const packageVersion = JSON.parse(readFileSync("package.json", "utf8")).version;
  return {
    productName: override.productName ?? base.productName,
    version: override.version ?? packageVersion,
    updater: { ...base.plugins.updater, ...override.plugins?.updater },
  };
}

function changelogFor(version) {
  const sections = readFileSync("CHANGELOG.md", "utf8").split(/^## /m).slice(1);
  const section = sections.find((text) => text.startsWith(`${version} `) || text.startsWith(`${version}\n`));
  return section?.split("\n").slice(1).join("\n").trim();
}

function checkReady({ version, updater }) {
  if (process.arch !== "arm64" || process.platform !== "darwin") fail("build on a Mac with Apple silicon");
  const cargo = readFileSync("src-tauri/Cargo.toml", "utf8");
  const cargoVersion = cargo.match(/^version = "(.+)"/m)?.[1];
  const packageVersion = JSON.parse(readFileSync("package.json", "utf8")).version;
  if (!rehearsal && !(/^homepage = "https:/m.test(cargo) && /^repository = "https:/m.test(cargo))) {
    fail("Cargo.toml needs the https homepage and repository that the About section links to");
  }
  if (cargoVersion !== packageVersion) fail(`Cargo.toml says ${cargoVersion}, package.json says ${packageVersion}`);
  if (!updater.pubkey || updater.endpoints.length === 0) {
    fail("the updater has no public key or address, so people who install this build could never update it");
  }
  if (!process.env.TAURI_SIGNING_PRIVATE_KEY) {
    fail("set TAURI_SIGNING_PRIVATE_KEY to the path of the update signing key");
  }
  if (rehearsal) return;
  if (read("git", ["status", "--porcelain"])) fail("commit or discard local changes first");
  if (!changelogFor(version)) fail(`CHANGELOG.md has no section for ${version}`);
  if (updater.dangerousInsecureTransportProtocol) fail("updates must use https");
}

function askPassword() {
  const script = 'read -rsp "Password of the update signing key: " password && echo >&2 && printf %s "$password"';
  return execFileSync("/bin/bash", ["-c", script], { encoding: "utf8", stdio: ["inherit", "pipe", "inherit"] });
}

function keyId(encoded) {
  const [, payload] = Buffer.from(encoded, "base64").toString("utf8").split("\n");
  return Buffer.from(payload, "base64").subarray(2, 10).toString("hex");
}

function checkSigningKey(pubkey, signingEnv) {
  const folder = mkdtempSync(join(tmpdir(), "devkit-release-"));
  const sample = join(folder, "sample");
  writeFileSync(sample, "sample");
  try {
    execFileSync("pnpm", ["tauri", "signer", "sign", sample], {
      stdio: "ignore",
      env: {
        ...process.env,
        TAURI_SIGNING_PRIVATE_KEY: undefined,
        TAURI_SIGNING_PRIVATE_KEY_PATH: signingEnv.TAURI_SIGNING_PRIVATE_KEY,
        TAURI_SIGNING_PRIVATE_KEY_PASSWORD: signingEnv.TAURI_SIGNING_PRIVATE_KEY_PASSWORD,
      },
    });
    if (keyId(readFileSync(`${sample}.sig`, "utf8")) !== keyId(pubkey)) {
      fail("the signing key does not match plugins.updater.pubkey, so installed copies would refuse this update");
    }
  } catch (error) {
    if (error.code || error.status) fail("the update signing key could not be opened. Check its path and password");
    throw error;
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
}

function checkBundle(app, executable) {
  read("codesign", ["--verify", "--deep", "--strict", app]);
  const requirement = read("codesign", ["-d", "-r-", app]);
  if (requirement.includes("cdhash") && !rehearsal) {
    fail("the app is signed ad hoc, so every update would lose the Accessibility permission");
  }
  if (readFileSync(executable).includes(homedir())) fail("the executable contains paths from this computer");
}

function isNotarized(app) {
  try {
    read("spctl", ["--assess", "--type", "execute", app]);
    return true;
  } catch {
    return false;
  }
}

const config = mergedConfig();
const { productName, version, updater } = config;
checkReady(config);

const signingEnv = {
  TAURI_SIGNING_PRIVATE_KEY: resolve(process.env.TAURI_SIGNING_PRIVATE_KEY),
  TAURI_SIGNING_PRIVATE_KEY_PASSWORD: process.env.TAURI_SIGNING_PRIVATE_KEY_PASSWORD ?? askPassword(),
};
checkSigningKey(updater.pubkey, signingEnv);

if (!options["skip-checks"]) {
  run("pnpm", ["check"]);
  run("node", ["scripts/third-party-licenses.mjs"]);
  if (!rehearsal && read("git", ["status", "--porcelain", LICENSES])) fail(`commit the updated ${LICENSES}`);
}

const identity = process.env.APPLE_SIGNING_IDENTITY ?? LOCAL_IDENTITY;
const configArgs = rehearsal ? ["--config", resolve(options.config)] : [];
run(
  "pnpm",
  ["tauri", "build", "--config", '{"bundle":{"createUpdaterArtifacts":true}}', ...configArgs],
  {
    ...signingEnv,
    APPLE_SIGNING_IDENTITY: identity,
    RUSTFLAGS: `--remap-path-prefix=${homedir()}=~`,
    // Outside CI, Tauri scripts Finder to arrange the disk image, which needs permission to control Finder.
    CI: "true",
  },
);

const targetDir = process.env.CARGO_TARGET_DIR ?? "src-tauri/target";
const bundles = join(targetDir, "release/bundle");
const app = join(bundles, "macos", `${productName}.app`);
checkBundle(app, join(app, "Contents/MacOS/devkit"));

const output = join("release", `v${version}`);
rmSync(output, { recursive: true, force: true });
mkdirSync(output, { recursive: true });

const assetName = productName.replaceAll(" ", "-");
const archive = `${assetName}_${version}_aarch64.app.tar.gz`;
cpSync(join(bundles, "macos", `${productName}.app.tar.gz`), join(output, archive));
const image = join(bundles, "dmg", `${productName}_${version}_aarch64.dmg`);
cpSync(image, join(output, `${assetName}.dmg`));

const downloads = updater.endpoints[0].replace(/latest\/download\/latest\.json$/, `download/v${version}`);
const address = downloads.endsWith("latest.json") ? downloads.replace(/\/latest\.json$/, "") : downloads;
writeFileSync(
  join(output, "latest.json"),
  `${JSON.stringify(
    {
      version,
      notes: changelogFor(version) ?? "",
      pub_date: new Date().toISOString(),
      platforms: {
        [UPDATER_PLATFORM]: {
          signature: readFileSync(join(bundles, "macos", `${productName}.app.tar.gz.sig`), "utf8"),
          url: `${address}/${archive}`,
        },
      },
    },
    null,
    2,
  )}\n`,
);

const sums = readdirSync(output)
  .sort()
  .map((name) => `${createHash("sha256").update(readFileSync(join(output, name))).digest("hex")}  ${name}`);
writeFileSync(join(output, "SHA256SUMS.txt"), `${sums.join("\n")}\n`);

console.log(`\n${output}\n${sums.join("\n")}`);
console.log(
  isNotarized(app)
    ? "\nNotarized: people can open the download normally."
    : "\nNot notarized: macOS blocks the first launch until people choose Open Anyway in System Settings.",
);
console.log("\nNothing was uploaded. docs/RELEASING.md has the publishing steps.");
