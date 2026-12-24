import { screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import { renderWithBackend } from "../../test/backend";
import type { ClipItem } from "./api";
import { ClipboardView } from "./ClipboardView";

const clip = (id: number, text: string, extra: Partial<ClipItem> = {}): ClipItem => ({
  id,
  text,
  image: null,
  hasFormatting: false,
  sourceApp: "Notes",
  copiedAt: Date.now(),
  pinned: false,
  ...extra,
});

const history = { clipboard_history: () => [clip(1, "first"), clip(2, "second", { pinned: true })] };

it("lists pinned items first and filters by text", async () => {
  await renderWithBackend(<ClipboardView />, { commands: history });
  await screen.findByText("first");
  expect(screen.getAllByText(/^(first|second)$/).map((node) => node.textContent)).toEqual(["second", "first"]);

  await userEvent.type(screen.getByRole("textbox"), "fir");
  expect(screen.queryByText("second")).not.toBeInTheDocument();
});

it("pastes the selected item with Enter, as plain text with Option", async () => {
  const backend = await renderWithBackend(<ClipboardView />, { commands: history });
  await screen.findByText("first");
  await userEvent.type(screen.getByRole("textbox"), "{Enter}{ArrowDown}{Alt>}{Enter}{/Alt}");
  await waitFor(() =>
    expect(backend.callsTo("clipboard_paste")).toEqual([
      { id: 2, plainText: false },
      { id: 1, plainText: true },
    ]),
  );
});

it("copies instead and explains the permission when pasting is not allowed", async () => {
  const backend = await renderWithBackend(<ClipboardView />, { commands: history, accessibility: false });
  await screen.findByText("first");
  await userEvent.type(screen.getByRole("textbox"), "{Enter}");
  expect(await screen.findByRole("button", { name: "Allow access" })).toBeInTheDocument();
  expect(backend.callsTo("clipboard_copy")).toEqual([{ id: 2 }]);
  expect(backend.callsTo("clipboard_paste")).toHaveLength(0);
});

it("asks before clearing and leaves pinned items out of the count", async () => {
  const backend = await renderWithBackend(<ClipboardView />, { commands: history });
  await userEvent.click(await screen.findByRole("button", { name: "Clear" }));
  expect(backend.callsTo("clipboard_clear")).toHaveLength(0);
  await userEvent.click(screen.getByRole("button", { name: "Delete 1 item?" }));
  expect(backend.callsTo("clipboard_clear")).toHaveLength(1);
});
