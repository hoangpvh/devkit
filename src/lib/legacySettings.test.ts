import { beforeEach, expect, it } from "vitest";
import { takeLegacyDisabledModules } from "./legacySettings";

const store = (value: string) => localStorage.setItem("devkit.settings", value);

beforeEach(() => localStorage.clear());

it("hands over modules disabled in 0.1 only once", () => {
  store(JSON.stringify({ disabledModules: ["ports", "removed-module"], theme: "dark" }));
  expect(takeLegacyDisabledModules()).toEqual(["ports"]);
  expect(takeLegacyDisabledModules()).toBeNull();
  expect(JSON.parse(localStorage.getItem("devkit.settings")!)).toEqual({ theme: "dark" });
});

it.each(["not json", "null", "{}", '{"disabledModules":[]}'])("ignores %s", (value) => {
  store(value);
  expect(takeLegacyDisabledModules()).toBeNull();
});
