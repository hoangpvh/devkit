import { openUrl } from "@tauri-apps/plugin-opener";
import { ErrorText } from "../../components/ErrorText";
import { usePreferences } from "../../lib/preferences";
import { useTransientError } from "../../lib/useTransientError";

const TERMS_URL = "https://mymemory.translated.net/terms-and-conditions";

export function ConsentNotice() {
  const { t, update } = usePreferences();
  const { error, attempt } = useTransientError();
  return (
    <div className="consent" role="region" aria-label={t("consent.title")}>
      <div className="consent-text">
        <h3>{t("consent.title")}</h3>
        <p>{t("consent.body")}</p>
        <p className="consent-warning">{t("consent.warning")}</p>
        <p className="muted">{t("consent.later")}</p>
      </div>
      <div className="consent-actions">
        <button className="primary-button small" onClick={() => update({ translationConsent: true })}>
          {t("consent.accept")}
        </button>
        <button className="link-button" onClick={() => attempt(openUrl(TERMS_URL))}>
          {t("consent.terms")}
        </button>
        {error && <ErrorText error={error} />}
      </div>
    </div>
  );
}
