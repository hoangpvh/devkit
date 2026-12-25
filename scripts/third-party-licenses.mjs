import { execFileSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import process from "node:process";

const OUTPUT = "src-tauri/resources/THIRD-PARTY-LICENSES.txt";
const TARGETS = ["aarch64-apple-darwin", "x86_64-pc-windows-msvc"];
const LICENSE_FILE = /^(licen[cs]e|copying|notice|unlicense)/i;

const run = (command, args, cwd = ".") =>
  execFileSync(command, args, { cwd, encoding: "utf8", maxBuffer: 256 * 1024 * 1024 });

function licenseTexts(folder) {
  if (!existsSync(folder)) return [];
  return readdirSync(folder, { withFileTypes: true })
    .filter((entry) => entry.isFile() && LICENSE_FILE.test(entry.name))
    .map((entry) => readFileSync(join(folder, entry.name), "utf8").trim());
}

function shippedCrates(target) {
  const tree = run("cargo", ["tree", "--target", target, "-e", "normal", "--prefix", "none", "--locked"], "src-tauri");
  const shipped = new Set(tree.split("\n").map((line) => line.split(" ").slice(0, 2).join(" ").replace(" v", " ")));
  const metadata = run("cargo", ["metadata", "--format-version", "1", "--filter-platform", target, "--locked"], "src-tauri");
  return JSON.parse(metadata)
    .packages.filter((crate) => crate.source && shipped.has(`${crate.name} ${crate.version}`))
    .map((crate) => ({
      name: `${crate.name} ${crate.version}`,
      license: crate.license ?? "see the project page",
      url: crate.repository ?? `https://crates.io/crates/${crate.name}`,
      texts: licenseTexts(dirname(crate.manifest_path)),
    }));
}

function shippedNpmPackages() {
  const byLicense = JSON.parse(run("pnpm", ["licenses", "list", "--prod", "--json"]));
  return Object.values(byLicense)
    .flat()
    .map((entry) => ({
      name: `${entry.name} ${entry.versions.join(", ")}`,
      license: entry.license,
      url: entry.homepage ?? `https://www.npmjs.com/package/${entry.name}`,
      texts: entry.paths.flatMap(licenseTexts),
    }));
}

function groupByText(packages) {
  const users = new Map();
  for (const { name, texts } of packages) {
    for (const text of texts) users.set(text, [...(users.get(text) ?? []), name]);
  }
  return [...users.entries()];
}

const crates = new Map(TARGETS.flatMap(shippedCrates).map((crate) => [crate.name, crate]));
const packages = [...shippedNpmPackages(), ...crates.values()].sort((a, b) => a.name.localeCompare(b.name, "en"));
if (packages.length === 0) {
  console.error("No packages found");
  process.exit(1);
}

const RULE = "=".repeat(80);
const overview = packages.map(({ name, license, url }) => `${name}\n  ${license}\n  ${url}`).join("\n");
const texts = groupByText(packages).map(([text, names]) => `${RULE}\n${names.join("\n")}\n${RULE}\n\n${text}`);

writeFileSync(
  OUTPUT,
  `DevKit includes the open source software listed here. Source code for each package is at its address.\n\n${overview}\n\n${texts.join("\n\n")}\n`,
);
console.log(`${OUTPUT}: ${packages.length} packages`);
