import { useCallback, useEffect, useState } from "react";
import { toAppError, type AppError } from "./errors";

const VISIBLE_MS = 4000;

/** Shows why an action failed for a few seconds. `attempt` reports the failure of any promise it is given. */
export function useTransientError() {
  const [error, setError] = useState<AppError | null>(null);

  useEffect(() => {
    if (!error) return;
    const timer = window.setTimeout(() => setError(null), VISIBLE_MS);
    return () => window.clearTimeout(timer);
  }, [error]);

  const attempt = useCallback(async (action: Promise<unknown>) => {
    try {
      await action;
      return true;
    } catch (reason) {
      setError(toAppError(reason));
      return false;
    }
  }, []);

  return { error, setError, attempt };
}
