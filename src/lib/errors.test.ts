import { describe, expect, it } from "vitest";
import { createTranslator } from "../i18n/messages";
import { describeError, toAppError } from "./errors";

const t = createTranslator("en");

describe("toAppError", () => {
  it("keeps an error the backend named", () => {
    const error = { code: "processGone" };
    expect(toAppError(error)).toBe(error);
  });

  it("turns anything else into an internal error that keeps the cause", () => {
    expect(toAppError("command not found")).toEqual({ code: "internal", detail: "command not found" });
    expect(toAppError({ code: "somethingNew" }).code).toBe("internal");
  });
});

describe("describeError", () => {
  it("hides technical detail when the message already explains the problem", () => {
    expect(describeError(t, { code: "translationOffline", detail: "dns error" })).not.toContain("dns");
  });

  it("shows the detail of an unexpected error", () => {
    expect(describeError(t, { code: "internal", detail: "boom" })).toBe("Something went wrong (boom)");
  });
});
