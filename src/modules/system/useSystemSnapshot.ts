import { useCallback, useState } from "react";
import { toAppError, type AppError } from "../../lib/errors";
import { usePollingWhileFocused } from "../../lib/usePollingWhileFocused";
import { systemSnapshot, type SystemSnapshot } from "./api";

const POLL_INTERVAL_MS = 2000;
export const HISTORY_LENGTH = 40;

export function useSystemSnapshot() {
  const [snapshot, setSnapshot] = useState<SystemSnapshot | null>(null);
  const [cpuHistory, setCpuHistory] = useState<number[]>([]);
  const [error, setError] = useState<AppError | null>(null);

  const refresh = useCallback(async () => {
    try {
      const next = await systemSnapshot();
      setSnapshot(next);
      setCpuHistory((history) => [...history, next.metrics.cpuPercent].slice(-HISTORY_LENGTH));
      setError(null);
    } catch (reason) {
      setError(toAppError(reason));
    }
  }, []);

  usePollingWhileFocused(refresh, POLL_INTERVAL_MS);
  return { snapshot, cpuHistory, error, refresh };
}
