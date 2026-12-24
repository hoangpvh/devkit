import { useEffect, useState } from "react";
import { X } from "lucide-react";
import { clipboardSettings, runningApps, setAppIgnored, type AppInfo } from "./api";

export function IgnoredApps() {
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
      <div className="ignored-title">Không ghi lịch sử khi copy từ các app này</div>
      <div className="ignored-chips">
        {ignored.map((app) => (
          <span key={app.bundleId} className="chip" title={app.bundleId}>
            {app.name}
            <button onClick={() => update(app, false)} title="Bỏ khỏi danh sách">
              <X size={11} />
            </button>
          </span>
        ))}
        {ignored.length === 0 && <span className="muted">Chưa có app nào</span>}
      </div>
      <select value="" onChange={(event) => addFromSelect(event.target.value)}>
        <option value="">+ Thêm app đang mở…</option>
        {candidates.map((app) => (
          <option key={app.bundleId} value={app.bundleId}>
            {app.name}
          </option>
        ))}
      </select>
    </div>
  );
}
