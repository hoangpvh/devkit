import { PermissionButtons } from "../components/PermissionPrompt";
import { Toggle } from "../components/Toggle";
import { useAccessibilityGranted } from "../lib/accessibility";
import { usePreferences } from "../lib/preferences";
import { useTransientFlag } from "../lib/useTransientFlag";
import { eraseAllClips } from "../modules/clipboard/api";

const CONFIRM_MS = 3000;

export function PrivacySettings() {
  const { preferences, t, update } = usePreferences();
  const granted = useAccessibilityGranted();
  const translateEnabled = !preferences.disabledModules.includes("translate");

  return (
    <section>
      <h2>{t("settings.privacy")}</h2>
      <div className="setting-row stacked">
        <div className="setting-row-line">
          <div>
            <div className="setting-label">{t("settings.accessibility")}</div>
            <div className="setting-hint">{t("settings.accessibilityHint")}</div>
          </div>
          <span className={`tag ${granted === false ? "warn" : ""}`}>
            {granted === false ? t("permission.waiting") : t("permission.granted")}
          </span>
        </div>
        {granted === false && <PermissionButtons />}
      </div>
      {translateEnabled && (
        <>
          <Toggle
            label={t("settings.bubble")}
            hint={t("settings.bubbleHint")}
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

function EraseClipboard() {
  const { t } = usePreferences();
  const [confirming, askConfirm] = useTransientFlag(CONFIRM_MS);

  return (
    <div className="setting-row">
      <div>
        <div className="setting-label">{t("settings.erase")}</div>
        <div className="setting-hint">{t("settings.eraseHint")}</div>
      </div>
      <button
        className={`pill-button ${confirming ? "danger" : ""}`}
        onClick={() => (confirming ? eraseAllClips() : askConfirm())}
      >
        {confirming ? t("settings.eraseConfirm") : t("settings.eraseButton")}
      </button>
    </div>
  );
}
