import { useEffect, useState } from "react";
import { X } from "lucide-react";
import { ErrorText } from "../../components/ErrorText";
import { useTranslator } from "../../lib/preferences";
import { useTransientError } from "../../lib/useTransientError";
import { clipboardSettings, runningApps, setAppIgnored, type AppInfo } from "./api";

export function IgnoredApps() {
  const t = useTranslator();
  const [ignored, setIgnored] = useState<AppInfo[]>([]);
  const [running, setRunning] = useState<AppInfo[]>([]);
  const { error, attempt } = useTransientError();

  useEffect(() => {
    void clipboardSettings().then((settings) => setIgnored(settings.ignoredApps));
    void runningApps().then(setRunning);
  }, []);

  const ignoredIds = new Set(ignored.map((app) => app.bundleId));
  const candidates = running.filter((app) => !ignoredIds.has(app.bundleId));

  function update(app: AppInfo, shouldIgnore: boolean) {
    void attempt(setAppIgnored(app, shouldIgnore).then((settings) => setIgnored(settings.ignoredApps)));
  }

  function addFromSelect(bundleId: string) {
    const app = running.find((candidate) => candidate.bundleId === bundleId);
    if (app) update(app, true);
  }

  return (
    <div className="ignored-apps">
      <div className="ignored-title">{t("clipboard.ignoredTitle")}</div>
      <div className="ignored-chips">
        {ignored.map((app) => (
          <span key={app.bundleId} className="chip" title={app.bundleId}>
            {app.name}
            <button onClick={() => update(app, false)} title={t("clipboard.ignoredRemove")}>
              <X size={11} />
            </button>
          </span>
        ))}
        {ignored.length === 0 && <span className="muted">{t("clipboard.ignoredNone")}</span>}
      </div>
      <select
        aria-label={t("clipboard.ignoredAdd")}
        value=""
        disabled={candidates.length === 0}
        onChange={(event) => addFromSelect(event.target.value)}
      >
        <option value="">{t(candidates.length > 0 ? "clipboard.ignoredAdd" : "clipboard.ignoredNoOthers")}</option>
        {candidates.map((app) => (
          <option key={app.bundleId} value={app.bundleId}>
            {app.name}
          </option>
        ))}
      </select>
      {error && <ErrorText error={error} />}
    </div>
  );
}
