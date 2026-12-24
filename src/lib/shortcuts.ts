import { useEffect, useState, type KeyboardEvent as ReactKeyboardEvent } from "react";
import { invoke } from "@tauri-apps/api/core";

export type ShortcutAction = "togglePopover" | "clipboardPicker" | "translateClipboard";

export interface Binding {
  action: ShortcutAction;
  accelerator: string;
  registered: boolean;
  available: boolean;
}

export const listShortcuts = () => invoke<Binding[]>("shortcuts_list");
export const setShortcut = (action: ShortcutAction, accelerator: string) =>
  invoke<Binding[]>("shortcuts_set", { action, accelerator });
export const resetShortcuts = () => invoke<Binding[]>("shortcuts_reset");
export const suspendShortcuts = (suspended: boolean) => invoke<void>("shortcuts_suspend", { suspended });

export function useShortcut(action: ShortcutAction): Binding | undefined {
  const [bindings, setBindings] = useState<Binding[]>([]);
  useEffect(() => {
    void listShortcuts().then(setBindings);
  }, []);
  return bindings.find((binding) => binding.action === action);
}

const NO_BREAK_SPACE = "\u00a0";

const MODIFIER_SYMBOLS: [string, string][] = [
  ["Ctrl", "⌃"],
  ["Alt", "⌥"],
  ["Shift", "⇧"],
  ["Cmd", "⌘"],
];

const KEY_LABELS: Record<string, string> = {
  Space: "Space",
  Enter: "↵",
  Backspace: "⌫",
  Tab: "⇥",
  ArrowUp: "↑",
  ArrowDown: "↓",
  ArrowLeft: "←",
  ArrowRight: "→",
  Comma: ",",
  Period: ".",
  Slash: "/",
  Backslash: "\\",
  Semicolon: ";",
  Quote: "'",
  BracketLeft: "[",
  BracketRight: "]",
  Backquote: "`",
  Minus: "-",
  Equal: "=",
};

const MODIFIER_CODES = new Set([
  "ShiftLeft",
  "ShiftRight",
  "ControlLeft",
  "ControlRight",
  "AltLeft",
  "AltRight",
  "MetaLeft",
  "MetaRight",
  "CapsLock",
  "Fn",
]);

function keyLabel(code: string): string {
  if (code.startsWith("Key")) return code.slice(3);
  if (code.startsWith("Digit")) return code.slice(5);
  return KEY_LABELS[code] ?? code;
}

export function formatAccelerator(accelerator: string): string {
  const parts = accelerator.split("+");
  const key = parts[parts.length - 1];
  const modifiers = MODIFIER_SYMBOLS.filter(([name]) => parts.includes(name)).map(([, symbol]) => symbol);
  return [...modifiers, keyLabel(key)].join(NO_BREAK_SPACE);
}

export const isModifierKey = (event: KeyboardEvent | ReactKeyboardEvent) => MODIFIER_CODES.has(event.code);

export function acceleratorFromEvent(event: KeyboardEvent | ReactKeyboardEvent): string | null {
  if (isModifierKey(event)) return null;
  const modifiers = [
    event.ctrlKey && "Ctrl",
    event.altKey && "Alt",
    event.shiftKey && "Shift",
    event.metaKey && "Cmd",
  ].filter(Boolean);
  const hasPrimaryModifier = event.ctrlKey || event.altKey || event.metaKey;
  if (!hasPrimaryModifier) return null;
  return [...modifiers, event.code].join("+");
}
