import { ErrorText } from "../components/ErrorText";
import { PermissionButtons } from "../components/PermissionPrompt";
import { Toggle } from "../components/Toggle";
import { useAccessibilityGranted } from "../lib/accessibility";
import { isWindows } from "../lib/platform";
import { usePreferences } from "../lib/preferences";
import { useTransientError } from "../lib/useTransientError";
import { useTransientFlag } from "../lib/useTransientFlag";
import { eraseAllClips } from "../modules/clipboard/api";

const CONFIRM_MS = 3000;
const ERASED_MS = 2500;

export function PrivacySettings() {
  const { preferences, t, update } = usePreferences();
  const granted = useAccessibilityGranted();
  const translateEnabled = !preferences.disabledModules.includes("translate");

  return (
    <section>
      <h2>{t("settings.privacy")}</h2>
      {!isWindows() && <AccessibilityRow granted={granted} />}
      {translateEnabled && (
        <>
          <Toggle
            label={t("settings.bubble")}
            hint={t(granted === false ? "settings.bubbleBlocked" : "settings.bubbleHint")}
            checked={preferences.selectionBubble}
            onChange={(selectionBubble) => update({ selectionBubble })}
          />
          <Toggle
            label={t("settings.consent")}
            hint={t("settings.consentHint")}
            checked={preferences.translationConsent}
            onChange={(translationConsent) => update({ translationConsent })}
          />
        </>
      )}
      <EraseClipboard />
    </section>
  );
}

function AccessibilityRow({ granted }: { granted: boolean | null }) {
  const { t } = usePreferences();
  return (
    <div className="setting-row stacked">
      <div className="setting-row-line">
        <div>
          <div className="setting-label">{t("settings.accessibility")}</div>
          <div className="setting-hint">{t("settings.accessibilityHint")}</div>
        </div>
        {granted !== null && (
          <span className={`tag ${granted ? "" : "warn"}`}>
            {granted ? t("permission.granted") : t("permission.waiting")}
          </span>
        )}
      </div>
      {granted === false && <PermissionButtons />}
    </div>
  );
}

function EraseClipboard() {
  const { t } = usePreferences();
  const [confirming, askConfirm] = useTransientFlag(CONFIRM_MS);
  const [erased, flashErased] = useTransientFlag(ERASED_MS);
  const { error, attempt } = useTransientError();

  async function erase() {
    if (await attempt(eraseAllClips())) flashErased();
  }

  function renderHint() {
    if (error) return <ErrorText error={error} />;
    return erased ? <span role="status">{t("settings.erased")}</span> : t("settings.eraseHint");
  }

  return (
    <div className="setting-row">
      <div>
        <div className="setting-label">{t("settings.erase")}</div>
        <div className="setting-hint">{renderHint()}</div>
      </div>
      <button
        className={`pill-button ${confirming && !erased ? "danger" : ""}`}
        disabled={erased}
        onClick={() => (confirming ? erase() : askConfirm())}
      >
        {confirming && !erased ? t("settings.eraseConfirm") : t("settings.eraseButton")}
      </button>
    </div>
  );
}
