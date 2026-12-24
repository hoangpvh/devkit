import type { ReactNode } from "react";
import { mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import { render, screen } from "@testing-library/react";
import { PreferencesProvider } from "../lib/PreferencesProvider";
import type { Preferences } from "../lib/preferences";

type CommandHandler = (args: Record<string, unknown>) => unknown;

interface BackendOptions {
  preferences?: Partial<Preferences>;
  accessibility?: boolean;
  commands?: Record<string, CommandHandler>;
}

const DEFAULT_PREFERENCES: Preferences = {
  language: "en",
  resolvedLanguage: "en",
  disabledModules: [],
  selectionBubble: true,
  translationConsent: false,
  checkForUpdates: true,
  onboarded: true,
};

const SHORTCUTS = [
  { action: "togglePopover", accelerator: "Alt+Space", registered: true, available: true },
  { action: "clipboardPicker", accelerator: "Alt+KeyV", registered: true, available: true },
  { action: "translateClipboard", accelerator: "Ctrl+Alt+KeyT", registered: true, available: true },
];

export function mockBackend({ preferences, accessibility = true, commands = {} }: BackendOptions = {}) {
  let saved: Preferences = { ...DEFAULT_PREFERENCES, ...preferences };
  const calls: { command: string; args: Record<string, unknown> }[] = [];

  const defaults: Record<string, CommandHandler> = {
    preferences_get: () => saved,
    preferences_update: ({ patch }) => {
      const changes = patch as Partial<Preferences>;
      saved = { ...saved, ...changes };
      if (changes.language && changes.language !== "system") saved.resolvedLanguage = changes.language;
      return saved;
    },
    accessibility_status: () => accessibility,
    accessibility_request: () => accessibility,
    installed_temporarily: () => false,
    updates_supported: () => true,
    updates_found: () => null,
    about_has_project_pages: () => true,
    shortcuts_list: () => SHORTCUTS,
    list_ports: () => [],
    clipboard_history: () => [],
    clipboard_settings: () => ({ ignoredApps: [] }),
    clipboard_running_apps: () => [],
    translate_email: () => null,
    translate_take_pending: () => null,
    "plugin:window|is_focused": () => false,
    "plugin:app|version": () => "1.0.0",
    "plugin:autostart|is_enabled": () => false,
  };
  const handlers = { ...defaults, ...commands };

  mockWindows("main");
  mockIPC(
    (command, args) => {
      const payload = (args ?? {}) as Record<string, unknown>;
      calls.push({ command, args: payload });
      return handlers[command]?.(payload);
    },
    { shouldMockEvents: true },
  );

  return {
    callsTo: (command: string) => calls.filter((call) => call.command === command).map((call) => call.args),
    preferences: () => saved,
  };
}

export async function renderWithBackend(ui: ReactNode, options?: BackendOptions) {
  const backend = mockBackend(options);
  render(
    <PreferencesProvider>
      <div data-testid="ready">{ui}</div>
    </PreferencesProvider>,
  );
  await screen.findByTestId("ready");
  return backend;
}
