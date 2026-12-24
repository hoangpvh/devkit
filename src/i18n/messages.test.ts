import { describe, expect, it } from "vitest";
import { en } from "./en";
import { createTranslator, type MessageKey } from "./messages";
import { vi } from "./vi";

const placeholders = (message: string) => [...message.matchAll(/\{(\w+)\}/g)].map(([, name]) => name).sort();
const keys = Object.keys(en) as MessageKey[];

describe("dictionaries", () => {
  it.each(keys)("%s uses the same placeholders in both languages", (key) => {
    expect(placeholders(vi[key])).toEqual(placeholders(en[key]));
  });

  it("has no empty message", () => {
    expect(keys.filter((key) => !en[key].trim() || !vi[key].trim())).toEqual([]);
  });

  it("has a singular for every plural", () => {
    const plurals = keys.filter((key) => key.endsWith(".other"));
    const missing = plurals.filter((key) => !(key.replace(/\.other$/, ".one") in en));
    expect(missing).toEqual([]);
  });
});

describe("createTranslator", () => {
  it("fills placeholders", () => {
    expect(createTranslator("en")("updates.available", { version: "1.2.0" })).toBe("DevKit 1.2.0 is available");
  });

  it("chooses the plural form for the language", () => {
    const english = createTranslator("en");
    expect(english.plural("clipboard.items", 1)).toBe("1 item");
    expect(english.plural("clipboard.items", 0)).toBe("0 items");
    expect(english.plural("clipboard.items", 1200)).toBe("1,200 items");
    expect(createTranslator("vi").plural("clipboard.items", 1200)).toMatch(/^1\.200 /);
  });
});
