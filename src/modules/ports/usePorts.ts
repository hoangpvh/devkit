import { useCallback, useState } from "react";
import { toAppError, type AppError } from "../../lib/errors";
import { usePollingWhileFocused } from "../../lib/usePollingWhileFocused";
import { listPorts, type ListeningPort } from "./api";

const POLL_INTERVAL_MS = 2500;

export function usePorts() {
  const [ports, setPorts] = useState<ListeningPort[] | null>(null);
  const [error, setError] = useState<AppError | null>(null);

  const refresh = useCallback(async () => {
    try {
      setPorts(await listPorts());
      setError(null);
    } catch (reason) {
      setError(toAppError(reason));
    }
  }, []);

  usePollingWhileFocused(refresh, POLL_INTERVAL_MS);
  return { ports, error, refresh };
}
