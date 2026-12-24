import { Download } from "lucide-react";
import { ErrorText } from "../components/ErrorText";
import { useTranslator } from "../lib/preferences";
import { ReleaseNotes } from "./ReleaseNotes";
import type { useUpdates } from "./useUpdates";

export function UpdateNotice({ updates }: { updates: ReturnType<typeof useUpdates> }) {
  const t = useTranslator();
  const { update, stage, progress, error, install } = updates;
  if (!update) return null;

  const installing = stage === "installing";
  const installingLabel =
    progress === null ? t("updates.installing") : t("updates.progress", { percent: progress });

  return (
    <div className="update-notice">
      <div className="update-notice-row">
        <span>{t("updates.available", { version: update.version })}</span>
        <button className="primary-button small" onClick={install} disabled={installing}>
          <Download size={13} /> {installing ? installingLabel : t("updates.install")}
        </button>
      </div>
      {update.notes && (
        <details>
          <summary>{t("updates.notes")}</summary>
          <ReleaseNotes markdown={update.notes} />
        </details>
      )}
      {error && <ErrorText error={error} />}
    </div>
  );
}
