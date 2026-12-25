import type { Translator } from "../i18n/messages";

const MINUTE = 60_000;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;

export function timeAgo(t: Translator, timestamp: number, now = Date.now()): string {
  const elapsed = now - timestamp;
  if (elapsed < MINUTE) return t("time.justNow");
  if (elapsed < HOUR) return t.plural("time.minutesAgo", Math.floor(elapsed / MINUTE));
  if (elapsed < DAY) return t.plural("time.hoursAgo", Math.floor(elapsed / HOUR));
  return t.plural("time.daysAgo", Math.floor(elapsed / DAY));
}

export function clock(totalSeconds: number): string {
  const minutes = Math.floor(totalSeconds / 60);
  const seconds = totalSeconds % 60;
  return `${String(minutes).padStart(2, "0")}:${String(seconds).padStart(2, "0")}`;
}

export function shortenPath(path: string): string {
  return path.replace(/^(\/Users\/[^/]+|[A-Z]:\\Users\\[^\\]+)/i, "~");
}

export function countdown(totalSeconds: number): string {
  const seconds = Math.max(0, Math.ceil(totalSeconds));
  const hours = Math.floor(seconds / 3600);
  const rest = clock(seconds % 3600);
  return hours > 0 ? `${hours}:${rest}` : rest;
}
