import { useEffect, useEffectEvent, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useWindowFocus } from "./useWindowFocus";

export function usePollingWhileFocused(task: () => void, intervalMs: number) {
  const [focused, setFocused] = useState(false);
  const runTask = useEffectEvent(task);

  useWindowFocus(setFocused);
  useEffect(() => {
    void getCurrentWindow().isFocused().then(setFocused);
  }, []);

  useEffect(() => {
    runTask();
    if (!focused) return;
    const timer = window.setInterval(() => runTask(), intervalMs);
    return () => window.clearInterval(timer);
  }, [focused, intervalMs]);
}
