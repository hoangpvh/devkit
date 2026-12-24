import { screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import type { ClipItem } from "../modules/clipboard/api";
import { renderWithBackend } from "../test/backend";
import { ClipboardPicker } from "./ClipboardPicker";
import { QuickTranslate } from "./QuickTranslate";

const clip: ClipItem = {
  id: 1,
  text: "copied text",
  image: null,
  hasFormatting: false,
  sourceApp: "Notes",
  copiedAt: Date.now(),
  pinned: false,
};

it("shows why the picker could not paste", async () => {
  await renderWithBackend(<ClipboardPicker />, {
    commands: {
      clipboard_history: () => [clip],
      clipboard_paste: () => {
        throw { code: "clipMissing" };
      },
    },
  });
  await screen.findAllByText("copied text");
  await userEvent.type(screen.getByRole("textbox"), "{Enter}");
  expect(await screen.findByRole("alert")).toHaveTextContent("no longer in the history");
});

it("invites to copy something when the history is empty, but not while it loads", async () => {
  let finishLoading: (items: ClipItem[]) => void = () => undefined;
  await renderWithBackend(<ClipboardPicker />, {
    commands: { clipboard_history: () => new Promise((resolve) => (finishLoading = resolve)) },
  });
  expect(screen.queryByText(/Copy something/)).not.toBeInTheDocument();
  finishLoading([]);
  expect(await screen.findByText(/Copy something/)).toBeInTheDocument();
});

const pending = (text: string | null, needsPermission = false) => ({
  translate_take_pending: () => ({ text, needsPermission }),
});

it("asks for the permission when the selection can't be read", async () => {
  await renderWithBackend(<QuickTranslate />, { commands: pending(null, true) });
  expect(await screen.findByRole("button", { name: "Allow access" })).toBeInTheDocument();
});

it("asks for consent before sending the selected text", async () => {
  const backend = await renderWithBackend(<QuickTranslate />, { commands: pending("Hello") });
  expect(await screen.findByRole("button", { name: "Allow and translate" })).toBeInTheDocument();
  expect(backend.callsTo("translate")).toHaveLength(0);
});

it("says when nothing was selected", async () => {
  await renderWithBackend(<QuickTranslate />, { commands: pending(null) });
  expect(await screen.findByText(/No text is selected/)).toBeInTheDocument();
});

it("offers to try again when the network is down", async () => {
  const backend = await renderWithBackend(<QuickTranslate />, {
    preferences: { translationConsent: true },
    commands: {
      ...pending("Hello"),
      translate: () => {
        throw { code: "translationOffline" };
      },
    },
  });
  await userEvent.click(await screen.findByRole("button", { name: "Try again" }));
  await waitFor(() => expect(backend.callsTo("translate")).toHaveLength(2));
});
