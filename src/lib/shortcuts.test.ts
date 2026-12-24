import { describe, expect, it } from "vitest";
import { acceleratorFromEvent, formatAccelerator } from "./shortcuts";

const press = (init: KeyboardEventInit) => new KeyboardEvent("keydown", init);

describe("acceleratorFromEvent", () => {
  it("reads the physical key, not the character it types", () => {
    expect(acceleratorFromEvent(press({ code: "KeyV", key: "√", altKey: true }))).toBe("Alt+KeyV");
  });

  it("waits for a key after the modifiers", () => {
    expect(acceleratorFromEvent(press({ code: "AltLeft", altKey: true }))).toBeNull();
  });

  it("refuses shortcuts that would swallow normal typing", () => {
    expect(acceleratorFromEvent(press({ code: "KeyA" }))).toBeNull();
    expect(acceleratorFromEvent(press({ code: "KeyA", shiftKey: true }))).toBeNull();
  });
});

it("shows modifiers in the order macOS uses", () => {
  expect(formatAccelerator("Cmd+Shift+Alt+Ctrl+Digit1").split("\u00a0")).toEqual(["⌃", "⌥", "⇧", "⌘", "1"]);
});
