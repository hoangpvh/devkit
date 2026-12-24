import { ErrorText } from "../components/ErrorText";
import { Toggle } from "../components/Toggle";
import { usePreferences } from "../lib/preferences";
import { useUpdatesSupported, type useUpdates } from "../updates/useUpdates";

export function UpdateSettings({ updates }: { updates: ReturnType<typeof useUpdates> }) {
  const { preferences, t, update } = usePreferences();
  const { stage, error, check } = updates;
  const supported = useUpdatesSupported();

  if (!supported) return null;

  return (
    <section>
      <h2>{t("updates.title")}</h2>
      <Toggle
        label={t("updates.auto")}
        hint={t("updates.autoHint")}
        checked={preferences.checkForUpdates}
        onChange={(checkForUpdates) => update({ checkForUpdates })}
      />
      <div className="setting-row">
        <div>
          <div className="setting-label">{t("updates.checkLabel")}</div>
          <div className="setting-hint">
            {error && <ErrorText error={error} />}
            {!error && (stage === "current" ? t("updates.current") : t("updates.checkHint"))}
          </div>
        </div>
        <button className="pill-button" onClick={check} disabled={stage === "checking" || stage === "installing"}>
          {stage === "checking" ? t("updates.checking") : t("updates.check")}
        </button>
      </div>
    </section>
  );
}
