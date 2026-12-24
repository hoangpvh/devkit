import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it } from "vitest";
import { renderWithBackend } from "../test/backend";
import { useUpdates } from "../updates/useUpdates";
import { SettingsView } from "./SettingsView";

const Settings = () => <SettingsView updates={useUpdates()} />;

const failing = (code: string) => () => {
  throw { code };
};

it("erases the history after a second click and says when it is done", async () => {
  const backend = await renderWithBackend(<Settings />);
  await userEvent.click(screen.getByRole("button", { name: "Erase" }));
  expect(backend.callsTo("clipboard_erase_all")).toHaveLength(0);

  await userEvent.click(screen.getByRole("button", { name: "Erase everything?" }));
  expect(await screen.findByRole("status")).toHaveTextContent("History erased");
  expect(backend.callsTo("clipboard_erase_all")).toHaveLength(1);
});

it("keeps the switch off and explains when opening at login fails", async () => {
  await renderWithBackend(<Settings />, { commands: { "plugin:autostart|enable": failing("internal") } });
  const toggle = screen.getByRole("switch", { name: /Open at login/ });
  await userEvent.click(toggle);
  expect(await screen.findByRole("alert")).toHaveTextContent("Something went wrong");
  expect(toggle).not.toBeChecked();
});

it("does not claim the permission is there before macOS has answered", async () => {
  await renderWithBackend(<Settings />, { commands: { accessibility_status: () => new Promise(() => undefined) } });
  expect(screen.queryByText("Access allowed")).not.toBeInTheDocument();
  expect(screen.queryByText("Not allowed yet")).not.toBeInTheDocument();
});

it("explains how to record a shortcut that has no modifier", async () => {
  await renderWithBackend(<Settings />);
  const recorder = await screen.findByRole("button", { name: /⌥.Space/ });
  await userEvent.click(recorder);
  await userEvent.keyboard("k");
  expect(await screen.findByRole("alert")).toHaveTextContent("Combine ⌃, ⌥ or ⌘ with another key");
  expect(recorder).toHaveTextContent("Space");
});

it("offers no update settings in a build that can't receive updates", async () => {
  await renderWithBackend(<Settings />, { commands: { updates_supported: () => false } });
  expect(await screen.findByText("DevKit 1.0.0")).toBeInTheDocument();
  expect(screen.queryByText("Updates")).not.toBeInTheDocument();
});

it("links to the project only when it has pages", async () => {
  const backend = await renderWithBackend(<Settings />);
  await userEvent.click(await screen.findByRole("button", { name: "Report a problem" }));
  expect(backend.callsTo("about_open_page")).toEqual([{ page: "issues" }]);
});

it("shows no project links before there is a project page", async () => {
  await renderWithBackend(<Settings />, { commands: { about_has_project_pages: () => false } });
  expect(await screen.findByRole("button", { name: "Open source licenses" })).toBeInTheDocument();
  expect(screen.queryByRole("button", { name: "Report a problem" })).not.toBeInTheDocument();
});

it("uninstalls only after saying what will be lost", async () => {
  const backend = await renderWithBackend(<Settings />, { commands: { uninstall: failing("uninstallFailed") } });
  await userEvent.click(screen.getByRole("button", { name: "Uninstall…" }));
  expect(screen.getByText(/can’t be recovered/)).toBeInTheDocument();
  await userEvent.click(screen.getByRole("button", { name: "Cancel" }));
  expect(backend.callsTo("uninstall")).toHaveLength(0);

  await userEvent.click(screen.getByRole("button", { name: "Uninstall…" }));
  await userEvent.click(screen.getByRole("button", { name: "Uninstall and quit" }));
  expect(await screen.findByRole("alert")).toHaveTextContent("drag it from Applications to the Trash");
});

it("reports a setting that could not be saved", async () => {
  const backend = await renderWithBackend(<Settings />, { commands: { preferences_update: failing("storageFailed") } });
  const row = screen.getByRole("switch", { name: /Ports/ });
  await userEvent.click(row);
  expect(backend.callsTo("preferences_update")).toHaveLength(1);
  expect(within(row.closest("label")!).getByText("Ports")).toBeInTheDocument();
  expect(row).toBeChecked();
});
