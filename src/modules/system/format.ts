import type { Translator } from "../../i18n/messages";
import { isWindows } from "../../lib/platform";

const UNITS = ["B", "KB", "MB", "GB", "TB"];
const MINUTES_PER_HOUR = 60;
const HOURS_PER_DAY = 24;

function formatWithBase(t: Translator, base: number, bytes: number): string {
  let value = bytes;
  let unit = 0;
  while (value >= base && unit < UNITS.length - 1) {
    value /= base;
    unit += 1;
  }
  const digits = value >= 100 || unit === 0 ? 0 : 1;
  const number = new Intl.NumberFormat(t.language, { minimumFractionDigits: digits, maximumFractionDigits: digits });
  return `${number.format(value)} ${UNITS[unit]}`;
}

export const formatBytes = (t: Translator, bytes: number) => formatWithBase(t, 1000, bytes);

// Both systems write GB, but macOS counts disks in powers of 1000 and Windows, like memory, in powers of 1024.
export const formatMemory = (t: Translator, bytes: number) => formatWithBase(t, 1024, bytes);
export const formatDisk = (t: Translator, bytes: number) => formatWithBase(t, isWindows() ? 1024 : 1000, bytes);

export const formatRate = (t: Translator, bytesPerSec: number) => `${formatBytes(t, bytesPerSec)}/s`;

export const formatPercent = (value: number) => `${Math.round(value)}%`;

export function formatUptime(t: Translator, totalSeconds: number): string {
  const totalMinutes = Math.floor(totalSeconds / 60);
  const days = Math.floor(totalMinutes / (MINUTES_PER_HOUR * HOURS_PER_DAY));
  const hours = Math.floor(totalMinutes / MINUTES_PER_HOUR) % HOURS_PER_DAY;
  const minutes = totalMinutes % MINUTES_PER_HOUR;
  if (days > 0) return t("time.uptimeDays", { days, hours });
  if (hours > 0) return t("time.uptimeHours", { hours, minutes });
  return t("time.uptimeMinutes", { minutes });
}
