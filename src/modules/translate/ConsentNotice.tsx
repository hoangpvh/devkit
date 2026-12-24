import { openUrl } from "@tauri-apps/plugin-opener";
import { usePreferences } from "../../lib/preferences";

const TERMS_URL = "https://mymemory.translated.net/terms-and-conditions";

export function ConsentNotice() {
  const { t, update } = usePreferences();
  return (
    <div className="consent" role="region" aria-label={t("consent.title")}>
      <h3>{t("consent.title")}</h3>
      <p>{t("consent.body")}</p>
      <p className="consent-warning">{t("consent.warning")}</p>
      <div className="consent-actions">
        <button className="primary-button small" onClick={() => update({ translationConsent: true })}>
          {t("consent.accept")}
        </button>
        <button className="link-button" onClick={() => openUrl(TERMS_URL)}>
          {t("consent.terms")}
        </button>
      </div>
      <p className="muted">{t("consent.later")}</p>
    </div>
  );
}
