import { useEffect, useState } from "react";
import { X } from "lucide-react";
import { useTranslator } from "../../lib/preferences";
import { clipboardSettings, runningApps, setAppIgnored, type AppInfo } from "./api";

export function IgnoredApps() {
  const t = useTranslator();
  const [ignored, setIgnored] = useState<AppInfo[]>([]);
  const [running, setRunning] = useState<AppInfo[]>([]);

  useEffect(() => {
    clipboardSettings().then((settings) => setIgnored(settings.ignoredApps));
    runningApps().then(setRunning);
  }, []);

  const ignoredIds = new Set(ignored.map((app) => app.bundleId));
  const candidates = running.filter((app) => !ignoredIds.has(app.bundleId));

  async function update(app: AppInfo, shouldIgnore: boolean) {
    const settings = await setAppIgnored(app, shouldIgnore);
    setIgnored(settings.ignoredApps);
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
      <select aria-label={t("clipboard.ignoredAdd")} value="" onChange={(event) => addFromSelect(event.target.value)}>
        <option value="">{t("clipboard.ignoredAdd")}</option>
        {candidates.map((app) => (
          <option key={app.bundleId} value={app.bundleId}>
            {app.name}
          </option>
        ))}
      </select>
    </div>
  );
}
