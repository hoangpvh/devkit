import { useCallback, useEffect, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { listPorts, type ListeningPort } from "./api";

const POLL_INTERVAL_MS = 2500;

export function usePorts() {
  const [ports, setPorts] = useState<ListeningPort[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);

  const refresh = useCallback(async () => {
    try {
      setPorts(await listPorts());
      setError(null);
    } catch (reason) {
      setError(String(reason));
    } finally {
      setLoading(false);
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

  return { ports, error, loading, refresh };
}
