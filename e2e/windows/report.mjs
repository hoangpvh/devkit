import { mkdirSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import process from "node:process";
import { setTimeout as sleep } from "node:timers/promises";
import { Desktop } from "./desktop.mjs";

export const OUTPUT = "e2e-results";
mkdirSync(OUTPUT, { recursive: true });

export const desktop = new Desktop();
const STEP_TIMEOUT = 90_000;
const results = [];

/**
 * Runs one step and carries on after a failure, so one run shows everything that is wrong.
 * Nothing works without a `required` step, so the run ends when one fails.
 */
export async function step(name, action, { required = false } = {}) {
  const started = Date.now();
  try {
    const note = await Promise.race([
      action(),
      sleep(STEP_TIMEOUT, undefined, { ref: false }).then(() => Promise.reject(new Error("took too long"))),
    ]);
    results.push({ name, passed: true, note });
    console.log(`ok    ${name}${note ? ` (${note})` : ""}  ${Date.now() - started} ms`);
  } catch (error) {
    results.push({ name, passed: false, note: error.message });
    console.log(`FAIL  ${name}: ${error.message}`);
    await desktop.screenshot(resolve(OUTPUT, `failed-${results.length}.png`)).catch(() => undefined);
    if (required) finish();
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
