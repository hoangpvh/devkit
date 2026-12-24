import type { ReactNode } from "react";

export type Tone = "normal" | "warn" | "danger";

const WARN_PERCENT = 75;
const DANGER_PERCENT = 90;

export function toneForPercent(percent: number): Tone {
  if (percent >= DANGER_PERCENT) return "danger";
  if (percent >= WARN_PERCENT) return "warn";
  return "normal";
}

interface MetricCardProps {
  label: string;
  value: string;
  detail: ReactNode;
  children?: ReactNode;
}

export function MetricCard({ label, value, detail, children }: MetricCardProps) {
  return (
    <div className="metric-card">
      <div className="metric-label">{label}</div>
      <div className="metric-value">{value}</div>
      <div className="metric-detail">{detail}</div>
      {children}
    </div>
  );
}

export function UsageBar({ percent, tone = toneForPercent(percent) }: { percent: number; tone?: Tone }) {
  return (
    <div className="usage-bar">
      <div className={`usage-fill ${tone}`} style={{ width: `${Math.min(100, percent)}%` }} />
    </div>
  );
}

export function Sparkline({ values, length }: { values: number[]; length: number }) {
  const step = 100 / (length - 1);
  const offset = length - values.length;
  const points = values.map((value, index) => `${(offset + index) * step},${100 - Math.min(100, value)}`);
  const area = points.length > 1 ? `${(offset * step).toFixed(2)},100 ${points.join(" ")} 100,100` : "";

  return (
    <svg className="sparkline" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden>
      {area && <polygon className="sparkline-area" points={area} />}
      {points.length > 1 && <polyline className="sparkline-line" points={points.join(" ")} />}
    </svg>
  );
}
