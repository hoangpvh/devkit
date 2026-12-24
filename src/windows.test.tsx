import { screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it } from "vitest";
import { ClipboardPicker } from "./floating/ClipboardPicker";
import { en } from "./i18n/en";
import { createTranslator, type MessageKey } from "./i18n/messages";
import { windowsMessages } from "./i18n/windows";
import { acceleratorFromEvent, formatAccelerator } from "./lib/shortcuts";
import { formatDisk, formatMemory } from "./modules/system/format";
import { Onboarding } from "./onboarding/Onboarding";
import { SettingsView } from "./settings/SettingsView";
import { renderWithBackend } from "./test/backend";
import { pretendToBeWindows } from "./test/windows";
import { useUpdates } from "./updates/useUpdates";

const MAC_WORDS = /macOS|\bMac\b|menu bar|thanh menu|Trash|Thùng rác|Applications folder|thư mục Ứng dụng|System Settings|notch|SIGKILL|[⌘⌥⌃⇧↵]/i;
const MAC_ONLY = /^(permission|settings\.accessibility|settings\.bubbleBlocked|welcome\.access|welcome\.moveFirst|error\.accessibilityRequired)/;
const LANGUAGES = ["en", "vi"] as const;

const Settings = () => <SettingsView updates={useUpdates()} />;

beforeEach(() => {
  pretendToBeWindows();
});

describe("messages", () => {
  it.each(LANGUAGES)("never talk about a Mac in %s", (language) => {
    const t = createTranslator(language);
    const shown = (Object.keys(en) as MessageKey[]).filter((key) => !MAC_ONLY.test(key));
    expect(shown.map((key) => `${key}: ${t(key)}`).filter((message) => MAC_WORDS.test(message))).toEqual([]);
  });

  it.each(LANGUAGES)("keep the placeholders of the message they replace in %s", (language) => {
    const placeholders = (message: string) => [...message.matchAll(/\{(\w+)\}/g)].map(([, name]) => name).sort();
    for (const [key, message] of Object.entries(windowsMessages[language])) {
      expect(placeholders(message), key).toEqual(placeholders(en[key as MessageKey]));
    }
  });
});

it("names shortcuts the way Windows does", () => {
  expect(formatAccelerator("Ctrl+Alt+KeyT")).toBe("Ctrl+Alt+T");
  expect(formatAccelerator("Cmd+Shift+Enter")).toBe("Win+Shift+Enter");
  expect(acceleratorFromEvent(new KeyboardEvent("keydown", { code: "KeyV", ctrlKey: true, shiftKey: true }))).toBe(
    "Ctrl+Shift+KeyV",
  );
});

it("counts disks the way File Explorer does", () => {
  const t = createTranslator("en");
  expect(formatDisk(t, 512_110_190_592)).toBe("477 GB");
  expect(formatDisk(t, 1024 ** 3)).toBe(formatMemory(t, 1024 ** 3));
});

it("picks a clip with Ctrl and a number, and leaves AltGr alone", async () => {
  const clip = { image: null, hasFormatting: false, sourceApp: "Notepad", copiedAt: Date.now(), pinned: false };
  const backend = await renderWithBackend(<ClipboardPicker />, {
    commands: {
      clipboard_history: () => [
        { ...clip, id: 1, text: "first" },
        { ...clip, id: 2, text: "second" },
      ],
    },
  });
  expect(await screen.findByText("Ctrl+2")).toBeInTheDocument();
  screen.getByRole("textbox").focus();
  await userEvent.keyboard("{Control>}{Alt>}2{/Alt}{/Control}");
  expect(backend.callsTo("clipboard_paste")).toHaveLength(0);
  await userEvent.keyboard("{Control>}2{/Control}");
  expect(backend.callsTo("clipboard_paste")).toEqual([{ id: 2, plainText: false }]);
});

it("introduces DevKit without asking for a permission Windows does not have", async () => {
  await renderWithBackend(<Onboarding />, { preferences: { onboarded: false } });
  expect(screen.getByText("Step 1 of 2")).toBeInTheDocument();
  expect(screen.getByRole("heading")).toHaveTextContent("next to the clock");
  await userEvent.click(screen.getByRole("button", { name: "Continue" }));
  expect(screen.getByRole("heading")).toHaveTextContent("What DevKit keeps, and what leaves this PC");
});

it("has no permission row in the settings", async () => {
  await renderWithBackend(<Settings />);
  expect(await screen.findByRole("switch", { name: /Start with Windows/ })).toBeInTheDocument();
  expect(screen.queryByText("Accessibility")).not.toBeInTheDocument();
});
