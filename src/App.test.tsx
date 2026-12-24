import { screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import App from "./App";
import { renderWithBackend } from "./test/backend";

it("walks a new user through the three steps before showing the tools", async () => {
  const backend = await renderWithBackend(<App />, { preferences: { onboarded: false }, accessibility: false });
  expect(screen.getByRole("heading", { name: "DevKit lives in your menu bar" })).toBeInTheDocument();

  await userEvent.click(screen.getByRole("button", { name: "Continue" }));
  expect(screen.getByRole("button", { name: "Allow access" })).toBeInTheDocument();
  expect(backend.callsTo("accessibility_request")).toHaveLength(0);

  await userEvent.click(screen.getByRole("button", { name: "Continue" }));
  await userEvent.click(screen.getByRole("switch", { name: /Save clipboard history/ }));
  await userEvent.click(screen.getByRole("button", { name: "Start using DevKit" }));

  expect(await screen.findByRole("navigation")).toBeInTheDocument();
  expect(backend.preferences()).toMatchObject({ onboarded: true, disabledModules: ["clipboard"] });
  expect(screen.queryByRole("button", { name: "Clipboard" })).not.toBeInTheDocument();
});

it("warns when the app runs from a temporary place", async () => {
  await renderWithBackend(<App />, {
    preferences: { onboarded: false },
    commands: { installed_temporarily: () => true },
  });
  expect(await screen.findByRole("alert")).toHaveTextContent("drag it into the Applications folder");
});

it("switches language at once", async () => {
  await renderWithBackend(<App />, { preferences: { onboarded: false } });
  await userEvent.selectOptions(screen.getByRole("combobox"), "vi");
  expect(await screen.findByRole("button", { name: "Tiếp tục" })).toBeInTheDocument();
  expect(document.documentElement.lang).toBe("vi");
});

it("offers an update that was found and reports a failed install", async () => {
  await renderWithBackend(<App />, {
    commands: {
      updates_found: () => ({ version: "1.0.1", notes: "Fixes" }),
      updates_install: () => {
        throw { code: "updateInstallFailed" };
      },
    },
  });
  expect(await screen.findByText("DevKit 1.0.1 is available")).toBeInTheDocument();
  await userEvent.click(screen.getByRole("button", { name: "Install and restart" }));
  expect(await screen.findByRole("alert")).toHaveTextContent("Could not install the update");
});
