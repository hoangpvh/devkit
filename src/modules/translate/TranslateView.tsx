import { useState } from "react";
import { Check, Copy, Eraser } from "lucide-react";
import { ErrorText } from "../../components/ErrorText";
import { usePreferences } from "../../lib/preferences";
import { useCopy } from "../../lib/useCopy";
import { useTransientError } from "../../lib/useTransientError";
import { ConsentNotice } from "./ConsentNotice";
import { detectedLanguageName, sourceLanguage, translatedLanguage } from "./languages";
import { LanguageSelect } from "./LanguageSelect";
import { QuotaFooter } from "./QuotaFooter";
import { SpeakButton } from "./SpeakButton";
import { useSpeech } from "./speech";
import { useTranslation } from "./useTranslation";

export function TranslateView() {
  const { preferences, t } = usePreferences();
  const allowed = preferences.translationConsent;
  const [source, setSource] = useState("");
  const { target, setTarget, result, error, loading, retry } = useTranslation(source, allowed);
  const { error: copyError, setError: setCopyError } = useTransientError();
  const { copied, copy } = useCopy({ onError: setCopyError });
  const speech = useSpeech();

  const barError = copyError ?? speech.error;
  const detectedName = detectedLanguageName(t, result?.detected);

  return (
    <div className="module translate">
      <div className="translate-pane">
        <textarea
          autoFocus
          className="translate-input"
          placeholder={t("translate.placeholder")}
          value={source}
          onChange={(event) => setSource(event.target.value)}
        />
        <div className="translate-bar">
          <span className="muted">{detectedName ? t("translate.detected", { language: detectedName }) : " "}</span>
          {source && (
            <span className="translate-actions">
              <SpeakButton
                label={t("translate.listen")}
                speaking={speech.speakingKey === "source"}
                onClick={() => speech.toggle("source", source, sourceLanguage(source, result))}
              />
              <button className="icon-button" title={t("translate.clear")} onClick={() => setSource("")}>
                <Eraser size={13} />
              </button>
            </span>
          )}
        </div>
      </div>

      <div className="translate-target">
        <span className="muted">{t("translate.target")}</span>
        <LanguageSelect value={target} onChange={setTarget} />
      </div>

      <div className={`translate-pane result ${loading ? "loading" : ""}`}>
        {allowed ? (
          <>
            <div className="translate-output">
              {error ? (
                <ErrorText error={error} onRetry={retry} />
              ) : (
                result?.text || (
                  <span className="muted">{loading ? t("translate.working") : t("translate.result")}</span>
                )
              )}
            </div>
            <div className="translate-bar">
              {barError ? (
                <ErrorText error={barError} />
              ) : (
                <span className="muted">{result?.truncated ? t("translate.truncated") : " "}</span>
              )}
              {result?.text && (
                <span className="translate-actions">
                  <SpeakButton
                    label={t("translate.listen")}
                    speaking={speech.speakingKey === "result"}
                    onClick={() => speech.toggle("result", result.text, translatedLanguage(target, result))}
                  />
                  <button className="icon-button" title={t("translate.copy")} onClick={() => copy(result.text)}>
                    {copied ? <Check size={13} /> : <Copy size={13} />}
                  </button>
                </span>
              )}
            </div>
          </>
        ) : (
          <ConsentNotice />
        )}
      </div>

      <QuotaFooter onEmailChanged={() => error && retry()} />
    </div>
  );
}
