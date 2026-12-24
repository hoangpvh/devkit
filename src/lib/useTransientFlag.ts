import { useCallback, useEffect, useState } from "react";

export function useTransientFlag(durationMs: number) {
  const [active, setActive] = useState(false);

  useEffect(() => {
    if (!active) return;
    const timer = window.setTimeout(() => setActive(false), durationMs);
    return () => window.clearTimeout(timer);
  }, [active, durationMs]);

  const trigger = useCallback(() => setActive(true), []);
  return [active, trigger] as const;
}
