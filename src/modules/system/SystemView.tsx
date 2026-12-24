import { useEffect, useMemo, useState } from "react";
import { Search } from "lucide-react";
import { setTrayMetrics, trayMetrics, type AppUsage, type TrayMetrics } from "./api";
import { AppRow } from "./AppRow";
import { formatBytes, formatPercent, formatRate, formatUptime, PRESSURE_LABELS } from "./format";
import { MetricCard, Sparkline, UsageBar, type Tone } from "./MetricCard";
import { useSystemSnapshot } from "./useSystemSnapshot";

type SortKey = "cpu" | "memory";

const VISIBLE_APPS = 30;
const ERROR_VISIBLE_MS = 4000;
const PRESSURE_TONES: Record<string, Tone> = { normal: "normal", warning: "warn", critical: "danger" };

const percentOf = (part: number, whole: number) => (whole > 0 ? (part * 100) / whole : 0);

function sortApps(apps: AppUsage[], key: SortKey) {
  const value = (app: AppUsage) => (key === "cpu" ? app.cpuPercent : app.memory);
  return [...apps].sort((a, b) => value(b) - value(a));
}

export function SystemView() {
  const { snapshot, cpuHistory, error, refresh, historyLength } = useSystemSnapshot();
  const [sortKey, setSortKey] = useState<SortKey>("cpu");
  const [query, setQuery] = useState("");
  const [actionError, setActionError] = useState<string | null>(null);
  const [tray, setTray] = useState<TrayMetrics | null>(null);

  useEffect(() => {
    trayMetrics().then(setTray);
  }, []);

  useEffect(() => {
    if (!actionError) return;
    const timer = window.setTimeout(() => setActionError(null), ERROR_VISIBLE_MS);
    return () => window.clearTimeout(timer);
  }, [actionError]);

  const visibleApps = useMemo(() => {
    const apps = snapshot?.apps ?? [];
    const needle = query.trim().toLowerCase();
    const matching = needle
      ? apps.filter((app) => app.name.toLowerCase().includes(needle) || app.pids.some((pid) => String(pid) === needle))
      : apps;
    return sortApps(matching, sortKey).slice(0, VISIBLE_APPS);
  }, [snapshot, query, sortKey]);

  function toggleTray(key: keyof TrayMetrics) {
    if (!tray) return;
    const next = { ...tray, [key]: !tray[key] };
    setTray(next);
    setTrayMetrics(next);
  }

  const metrics = snapshot?.metrics;
  const message = actionError ?? error;

  return (
    <div className="module system">
      {metrics ? (
        <div className="metric-grid">
          <MetricCard label="CPU" value={formatPercent(metrics.cpuPercent)} detail={`${metrics.cpuCores} lõi`}>
            <Sparkline values={cpuHistory} length={historyLength} />
          </MetricCard>
          <MetricCard
            label="Bộ nhớ"
            value={formatBytes(metrics.memoryUsed)}
            detail={
              <>
                / {formatBytes(metrics.memoryTotal)} ·{" "}
                <span className={`pressure ${PRESSURE_TONES[metrics.memoryPressure]}`}>
                  {PRESSURE_LABELS[metrics.memoryPressure]}
                </span>
              </>
            }
          >
            <UsageBar
              percent={percentOf(metrics.memoryUsed, metrics.memoryTotal)}
              tone={PRESSURE_TONES[metrics.memoryPressure]}
            />
          </MetricCard>
          <MetricCard
            label="Ổ đĩa"
            value={`Còn ${formatBytes(metrics.diskTotal - metrics.diskUsed)}`}
            detail={`${formatBytes(metrics.diskUsed)} / ${formatBytes(metrics.diskTotal)}`}
          >
            <UsageBar percent={percentOf(metrics.diskUsed, metrics.diskTotal)} />
          </MetricCard>
          <MetricCard
            label="Mạng"
            value={`↓ ${formatRate(metrics.networkDownPerSec)}`}
            detail={`↑ ${formatRate(metrics.networkUpPerSec)}`}
          />
        </div>
      ) : (
        <div className="metric-grid placeholder" />
      )}

      <div className="toolbar">
        <div className="search">
          <Search size={13} />
          <input placeholder="Tìm app, tiến trình, PID…" value={query} onChange={(event) => setQuery(event.target.value)} />
        </div>
        <div className="segmented">
          <button className={sortKey === "cpu" ? "active" : ""} onClick={() => setSortKey("cpu")}>
            CPU
          </button>
          <button className={sortKey === "memory" ? "active" : ""} onClick={() => setSortKey("memory")}>
            Bộ nhớ
          </button>
        </div>
      </div>

      <ul className="port-list app-list">
        {visibleApps.map((app) => (
          <AppRow key={app.name} app={app} onChanged={refresh} onError={setActionError} />
        ))}
        {snapshot && visibleApps.length === 0 && <li className="empty">Không có app nào khớp</li>}
      </ul>

      {message && <div className="banner error">{message}</div>}

      <footer className="statusbar">
        <span>{metrics ? `Bật máy ${formatUptime(metrics.uptimeSecs)}` : "Đang đo…"}</span>
        {tray && (
          <span className="tray-toggles">
            Thanh menu:
            <label className="checkbox">
              <input type="checkbox" checked={tray.cpu} onChange={() => toggleTray("cpu")} />
              CPU
            </label>
            <label className="checkbox">
              <input type="checkbox" checked={tray.memory} onChange={() => toggleTray("memory")} />
              RAM
            </label>
          </span>
        )}
      </footer>
    </div>
  );
}
