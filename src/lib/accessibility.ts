import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useTauriEvent } from "./useTauriEvent";
import { useWindowFocus } from "./useWindowFocus";

const GRANTED_EVENT = "permissions://accessibility-granted";

export function requestAccessibility() {
  void invoke("accessibility_request");
}

export function openAccessibilitySettings() {
  void invoke("accessibility_open_settings");
}

/** `null` until macOS has answered. */
export function useAccessibilityGranted(): boolean | null {
  const [granted, setGranted] = useState<boolean | null>(null);
  const refresh = useCallback(() => {
    void invoke<boolean>("accessibility_status").then(setGranted);
  }, []);

  useEffect(refresh, [refresh]);
  useWindowFocus((focused) => focused && refresh());
  useTauriEvent(GRANTED_EVENT, () => setGranted(true));
  return granted;
}
