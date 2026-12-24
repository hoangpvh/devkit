import { useEffect, useMemo, useState } from "react";
import { Search } from "lucide-react";
import { ErrorBanner, ErrorText } from "../../components/ErrorText";
import { Segmented } from "../../components/Segmented";
import { useTranslator } from "../../lib/preferences";
import { useTransientError } from "../../lib/useTransientError";
import { setTrayMetrics, trayMetrics, type AppUsage, type TrayMetrics } from "./api";
import { AppRow } from "./AppRow";
import { formatBytes, formatMemory, formatPercent, formatRate, formatUptime } from "./format";
import { MetricCard, Sparkline, UsageBar } from "./MetricCard";
import type { Tone } from "./tone";
import { HISTORY_LENGTH, useSystemSnapshot } from "./useSystemSnapshot";

type SortKey = "cpu" | "memory";

const VISIBLE_APPS = 30;
const PRESSURE_TONES: Record<string, Tone> = { normal: "normal", warning: "warn", critical: "danger" };

const percentOf = (part: number, whole: number) => (whole > 0 ? (part * 100) / whole : 0);

function sortApps(apps: AppUsage[], key: SortKey) {
  const value = (app: AppUsage) => (key === "cpu" ? app.cpuPercent : app.memory);
  return [...apps].sort((a, b) => value(b) - value(a));
}

export function SystemView() {
  const t = useTranslator();
  const { snapshot, cpuHistory, error, refresh } = useSystemSnapshot();
  const [sortKey, setSortKey] = useState<SortKey>("cpu");
  const [query, setQuery] = useState("");
  const { error: actionError, setError: setActionError, attempt } = useTransientError();
  const [tray, setTray] = useState<TrayMetrics | null>(null);

  useEffect(() => {
    void trayMetrics().then(setTray);
  }, []);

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
    void attempt(setTrayMetrics(next));
  }

  const metrics = snapshot?.metrics;

  return (
    <div className="module system">
      {metrics ? (
        <div className="metric-grid">
          <MetricCard label="CPU" value={formatPercent(metrics.cpuPercent)} detail={t("system.cores", { count: metrics.cpuCores })}>
            <Sparkline values={cpuHistory} length={HISTORY_LENGTH} />
          </MetricCard>
          <MetricCard
            label={t("system.memory")}
            value={formatMemory(t, metrics.memoryUsed)}
            detail={
              <>
                {t("system.ofTotal", { size: formatMemory(t, metrics.memoryTotal) })} ·{" "}
                <span className={`pressure ${PRESSURE_TONES[metrics.memoryPressure]}`}>
                  {t(`system.pressure.${metrics.memoryPressure}`)}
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
            label={t("system.disk")}
            value={t("system.free", { size: formatBytes(t, metrics.diskTotal - metrics.diskUsed) })}
            detail={t("system.ofTotal", { size: formatBytes(t, metrics.diskTotal) })}
          >
            <UsageBar percent={percentOf(metrics.diskUsed, metrics.diskTotal)} />
          </MetricCard>
          <MetricCard
            label={t("system.network")}
            value={`↓ ${formatRate(t, metrics.networkDownPerSec)}`}
            detail={`↑ ${formatRate(t, metrics.networkUpPerSec)}`}
          />
        </div>
      ) : (
        <div className="metric-grid placeholder">
          {error ? <ErrorText error={error} onRetry={refresh} /> : <p className="muted">{t("system.measuring")}</p>}
        </div>
      )}

      <div className="toolbar">
        <div className="search">
          <Search size={13} />
          <input
            placeholder={t("system.search")}
            value={query}
            onChange={(event) => setQuery(event.target.value)}
          />
        </div>
        <Segmented
          options={[
            { value: "cpu", label: "CPU" },
            { value: "memory", label: t("system.memory") },
          ]}
          value={sortKey}
          onChange={setSortKey}
        />
      </div>

      <ul className="port-list app-list">
        {visibleApps.map((app) => (
          <AppRow key={app.name} app={app} onChanged={refresh} onError={setActionError} />
        ))}
        {snapshot && visibleApps.length === 0 && <li className="empty">{t("system.noMatch")}</li>}
      </ul>

      <ErrorBanner error={actionError ?? (snapshot && error)} />

      <footer className="statusbar">
        <span>{metrics ? t("system.uptime", { uptime: formatUptime(t, metrics.uptimeSecs) }) : ""}</span>
        {tray && (
          <span className="tray-toggles">
            {t("system.menuBar")}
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
