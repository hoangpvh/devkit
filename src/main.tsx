import React, { type ComponentType } from "react";
import ReactDOM from "react-dom/client";
import { getCurrentWindow } from "@tauri-apps/api/window";
import App from "./App";
import { ClipboardPicker } from "./floating/ClipboardPicker";
import { KeyboardLockOverlay } from "./floating/KeyboardLockOverlay";
import { QuickTranslate } from "./floating/QuickTranslate";
import { SelectionBubble } from "./floating/SelectionBubble";
import { blockBrowserDefaults } from "./lib/browserDefaults";
import { isWindows } from "./lib/platform";
import { PreferencesProvider } from "./lib/PreferencesProvider";
import "./styles.css";
import "./windows.css";

const VIEWS_BY_WINDOW: Record<string, ComponentType> = {
  picker: ClipboardPicker,
  translator: QuickTranslate,
  bubble: SelectionBubble,
  keylock: KeyboardLockOverlay,
};

if (isWindows()) {
  document.documentElement.dataset.platform = "windows";
  blockBrowserDefaults();
}

const Root = VIEWS_BY_WINDOW[getCurrentWindow().label] ?? App;

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <PreferencesProvider>
      <Root />
    </PreferencesProvider>
  </React.StrictMode>,
);
