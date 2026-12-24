import { useCallback, useEffect, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { systemSnapshot, type SystemSnapshot } from "./api";

const POLL_INTERVAL_MS = 2000;
const HISTORY_LENGTH = 40;

export function useSystemSnapshot() {
  const [snapshot, setSnapshot] = useState<SystemSnapshot | null>(null);
  const [cpuHistory, setCpuHistory] = useState<number[]>([]);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    try {
      const next = await systemSnapshot();
      setSnapshot(next);
      setCpuHistory((history) => [...history, next.metrics.cpuPercent].slice(-HISTORY_LENGTH));
      setError(null);
    } catch (reason) {
      setError(String(reason));
    }
  }, []);

  useEffect(() => {
    const appWindow = getCurrentWindow();
    let timer: number | undefined;

    const startPolling = () => {
      refresh();
      window.clearInterval(timer);
      timer = window.setInterval(refresh, POLL_INTERVAL_MS);
    };
    const stopPolling = () => window.clearInterval(timer);

    refresh();
    appWindow.isFocused().then((focused) => focused && startPolling());
    const unlisten = appWindow.onFocusChanged(({ payload: focused }) =>
      focused ? startPolling() : stopPolling(),
    );

    return () => {
      stopPolling();
      unlisten.then((dispose) => dispose());
    };
  }, [refresh]);

  return { snapshot, cpuHistory, error, refresh, historyLength: HISTORY_LENGTH };
}
