import { useEffect, useState } from "react";
import type { AppError } from "./errors";

const VISIBLE_MS = 4000;

export function useTransientError() {
  const [error, setError] = useState<AppError | null>(null);

  useEffect(() => {
    if (!error) return;
    const timer = window.setTimeout(() => setError(null), VISIBLE_MS);
    return () => window.clearTimeout(timer);
  }, [error]);

  return [error, setError] as const;
}
