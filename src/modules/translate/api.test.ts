import { describe, expect, it } from "vitest";
import { mockBackend } from "../../test/backend";
import { translateAuto } from "./api";

const answerDetecting = (detected: string) => ({
  translate: ({ text, target }: Record<string, unknown>) => ({ text: `${target}:${text}`, detected, truncated: false }),
});

describe("translateAuto", () => {
  it("sends Vietnamese text once, straight to English", async () => {
    const backend = mockBackend({ commands: answerDetecting("en") });
    const result = await translateAuto("Xin chào bạn", "auto");
    expect(result).toMatchObject({ text: "en:Xin chào bạn", detected: "vi" });
    expect(backend.callsTo("translate")).toHaveLength(1);
  });

  it("sends other languages once, to Vietnamese", async () => {
    const backend = mockBackend({ commands: answerDetecting("en") });
    expect((await translateAuto("Hello", "auto")).text).toBe("vi:Hello");
    expect(backend.callsTo("translate")).toHaveLength(1);
  });

  it("switches to English when the service finds Vietnamese typed without accents", async () => {
    mockBackend({ commands: answerDetecting("vi-VN") });
    expect((await translateAuto("xin chao", "auto")).text).toBe("en:xin chao");
  });

  it("respects a chosen language", async () => {
    const backend = mockBackend({ commands: answerDetecting("vi") });
    await translateAuto("Xin chào", "ja");
    expect(backend.callsTo("translate")).toEqual([{ text: "Xin chào", target: "ja" }]);
  });
});
