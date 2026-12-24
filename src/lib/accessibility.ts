import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useTauriEvent } from "./useTauriEvent";
import { useWindowFocus } from "./useWindowFocus";

const GRANTED_EVENT = "permissions://accessibility-granted";

export const requestAccessibility = () => invoke<boolean>("accessibility_request");
export const openAccessibilitySettings = () => invoke<void>("accessibility_open_settings");

/** `null` until macOS has answered. */
export function useAccessibilityGranted(): boolean | null {
  const [granted, setGranted] = useState<boolean | null>(null);
  const refresh = useCallback(() => {
    invoke<boolean>("accessibility_status").then(setGranted);
  }, []);

  useEffect(refresh, [refresh]);
  useWindowFocus((focused) => focused && refresh());
  useTauriEvent(GRANTED_EVENT, () => setGranted(true));
  return granted;
}
