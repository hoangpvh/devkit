import { useEffect, useState } from "react";

const TICK_MS = 1000;

export function useSecondsUntil(deadlineMs: number | null | undefined): number | null {
  const [now, setNow] = useState(Date.now);

  useEffect(() => {
    if (!deadlineMs) return;
    const tick = () => setNow(Date.now());
    const firstTick = window.setTimeout(tick);
    const timer = window.setInterval(tick, TICK_MS);
    return () => {
      window.clearTimeout(firstTick);
      window.clearInterval(timer);
    };
  }, [deadlineMs]);

  return deadlineMs ? Math.max(0, (deadlineMs - now) / 1000) : null;
}
