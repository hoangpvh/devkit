import { describe, expect, it } from "vitest";
import { createTranslator } from "../i18n/messages";
import { countdown, shortenPath, timeAgo } from "./format";

const t = createTranslator("en");
const NOW = 1_800_000_000_000;
const MINUTE = 60_000;

describe("timeAgo", () => {
  it.each([
    [0, "just now"],
    [MINUTE, "1 minute ago"],
    [59 * MINUTE, "59 minutes ago"],
    [60 * MINUTE, "1 hour ago"],
    [25 * 60 * MINUTE, "1 day ago"],
  ])("describes %i ms", (elapsed, expected) => {
    expect(timeAgo(t, NOW - elapsed, NOW)).toBe(expected);
  });
});

describe("countdown", () => {
  it("adds hours only when needed and never goes below zero", () => {
    expect(countdown(65)).toBe("01:05");
    expect(countdown(3665)).toBe("1:01:05");
    expect(countdown(-3)).toBe("00:00");
  });
});

it("shortens the home folder", () => {
  expect(shortenPath("/Users/someone/code/app")).toBe("~/code/app");
  expect(shortenPath("/opt/app")).toBe("/opt/app");
  expect(shortenPath("C:\\Users\\someone\\code")).toBe("~\\code");
  expect(shortenPath("D:\\work")).toBe("D:\\work");
});
