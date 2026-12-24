export type Tone = "normal" | "warn" | "danger";

const WARN_PERCENT = 75;
const DANGER_PERCENT = 90;

export function toneForPercent(percent: number): Tone {
  if (percent >= DANGER_PERCENT) return "danger";
  if (percent >= WARN_PERCENT) return "warn";
  return "normal";
}
