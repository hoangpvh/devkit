import { mkdirSync, writeFileSync } from "node:fs";
import process from "node:process";

export const OUTPUT = "e2e-results";
mkdirSync(OUTPUT, { recursive: true });

const results = [];

/** Runs one step and carries on after a failure, so one run shows everything that is wrong. */
export async function step(name, action) {
  const started = Date.now();
  try {
    const note = await action();
    results.push({ name, passed: true, note });
    console.log(`ok    ${name}${note ? ` (${note})` : ""}  ${Date.now() - started} ms`);
  } catch (error) {
    results.push({ name, passed: false, note: error.message });
    console.log(`FAIL  ${name}: ${error.message}`);
  }
}

export function check(condition, message) {
  if (!condition) throw new Error(message);
}

export function finish() {
  const failed = results.filter((result) => !result.passed);
  writeFileSync(`${OUTPUT}/report.json`, JSON.stringify(results, null, 2));
  console.log(`\n${results.length} steps, ${failed.length} failed`);
  process.exit(failed.length > 0 ? 1 : 0);
}
