import { screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import { renderWithBackend } from "../../test/backend";
import { TranslateView } from "./TranslateView";

const translated = { translate: () => ({ text: "Xin chào", detected: "en", truncated: false }) };

it("sends nothing until the user agrees, then translates what was already typed", async () => {
  const backend = await renderWithBackend(<TranslateView />, { commands: translated });
  await userEvent.type(screen.getByRole("textbox"), "Hello");
  await new Promise((resolve) => setTimeout(resolve, 700));
  expect(backend.callsTo("translate")).toHaveLength(0);

  await userEvent.click(screen.getByRole("button", { name: "Allow and translate" }));
  expect(await screen.findByText("Xin chào")).toBeInTheDocument();
  expect(backend.preferences().translationConsent).toBe(true);
});

it("explains a failure and tries again on request", async () => {
  let attempts = 0;
  const backend = await renderWithBackend(<TranslateView />, {
    preferences: { translationConsent: true },
    commands: {
      translate: () => {
        attempts += 1;
        if (attempts === 1) throw { code: "translationOffline" };
        return { text: "Xin chào", detected: "en", truncated: false };
      },
    },
  });
  await userEvent.type(screen.getByRole("textbox"), "Hello");
  expect(await screen.findByRole("alert")).toHaveTextContent("Could not reach the translation service");

  await userEvent.click(screen.getByRole("button", { name: "Try again" }));
  expect(await screen.findByText("Xin chào")).toBeInTheDocument();
  expect(backend.callsTo("translate")).toHaveLength(2);
});

it("says so when only part of the text was translated", async () => {
  await renderWithBackend(<TranslateView />, {
    preferences: { translationConsent: true },
    commands: { translate: () => ({ text: "Xin chào", detected: "en", truncated: true }) },
  });
  await userEvent.type(screen.getByRole("textbox"), "Hello");
  await waitFor(() => expect(screen.getByText(/Only the first 5,000 characters/)).toBeInTheDocument());
});

it("only mentions selecting text in other apps when that works", async () => {
  await renderWithBackend(<TranslateView />, { accessibility: false });
  expect(await screen.findByRole("button", { name: "Translate in any app" })).toBeInTheDocument();
  expect(screen.queryByText(/select text/)).not.toBeInTheDocument();
});

it("explains a missing voice", async () => {
  await renderWithBackend(<TranslateView />, {
    preferences: { translationConsent: true },
    commands: {
      ...translated,
      speech_speak: () => {
        throw { code: "voiceMissing" };
      },
    },
  });
  await userEvent.type(screen.getByRole("textbox"), "Hello");
  await userEvent.click(screen.getByRole("button", { name: "Listen" }));
  expect(await screen.findByRole("alert")).toHaveTextContent("no voice for that language");
});
