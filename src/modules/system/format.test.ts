import { describe, expect, it } from "vitest";
import { createTranslator } from "../../i18n/messages";
import { formatBytes, formatMemory, formatUptime } from "./format";

const GIB = 1024 ** 3;
const t = createTranslator("en");

describe("sizes match what macOS shows", () => {
  it("calls 16 GiB of memory 16 GB", () => {
    expect(formatMemory(t, 16 * GIB)).toBe("16.0 GB");
    expect(formatMemory(t, 300 * 1024 ** 2)).toBe("300 MB");
  });

  it("counts disk space in thousands", () => {
    expect(formatBytes(t, 245_000_000_000)).toBe("245 GB");
    expect(formatBytes(t, 999)).toBe("999 B");
  });

  it("writes the decimal point the way the language does", () => {
    expect(formatMemory(createTranslator("vi"), 1.5 * GIB)).toBe("1,5 GB");
  });
});

it("shows only the two largest units of uptime", () => {
  expect(formatUptime(t, 59)).toBe("0m");
  expect(formatUptime(t, 3 * 3600 + 120)).toBe("3h 2m");
  expect(formatUptime(t, 50 * 3600)).toBe("2d 2h");
});
