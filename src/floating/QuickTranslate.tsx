import { useCallback, useEffect, useEffectEvent, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Check, Copy, X } from "lucide-react";
import { ErrorBanner, ErrorText } from "../components/ErrorText";
import { PermissionPrompt } from "../components/PermissionPrompt";
import { usePreferences } from "../lib/preferences";
import { hasCommandKey } from "../lib/shortcuts";
import { useCopy } from "../lib/useCopy";
import { useTauriEvent } from "../lib/useTauriEvent";
import { useTransientError } from "../lib/useTransientError";
import { useWindowFocus } from "../lib/useWindowFocus";
import { TRANSLATE_PENDING_EVENT, takePendingTranslation } from "../modules/translate/api";
import { ConsentNotice } from "../modules/translate/ConsentNotice";
import { sourceLanguage, translatedLanguage } from "../modules/translate/languages";
import { LanguageSelect } from "../modules/translate/LanguageSelect";
import { SpeakButton } from "../modules/translate/SpeakButton";
import { stopSpeaking, useSpeech } from "../modules/translate/speech";
import { useTranslation } from "../modules/translate/useTranslation";

function dismiss() {
  stopSpeaking();
  void invoke("floating_dismiss", { label: "translator" });
}

export function QuickTranslate() {
  const { preferences, saveError, t } = usePreferences();
  const allowed = preferences.translationConsent;
  const [selection, setSelection] = useState<string | null>(null);
  const source = selection ?? "";
  const [needsPermission, setNeedsPermission] = useState(false);
  const { target, setTarget, result, error, loading, retry } = useTranslation(source, allowed, 0);
  const { error: copyError, setError: setCopyError } = useTransientError();
  const { copied, copy } = useCopy({ onError: setCopyError });
  const speech = useSpeech();

  const loadPending = useCallback(() => {
    void takePendingTranslation().then((pending) => {
      if (!pending) return;
      stopSpeaking();
      setNeedsPermission(pending.needsPermission);
      setSelection(pending.text ?? "");
    });
  }, []);

  useEffect(loadPending, [loadPending]);
  useTauriEvent(TRANSLATE_PENDING_EVENT, loadPending);
  useWindowFocus((focused) => {
    if (!focused) stopSpeaking();
  });

  function copyResult() {
    if (result?.text) void copy(result.text);
  }

  const onKeyDown = useEffectEvent((event: KeyboardEvent) => {
    if (event.key === "Escape") {
      event.preventDefault();
      dismiss();
    } else if (event.key === "c" && hasCommandKey(event) && !window.getSelection()?.toString()) {
      event.preventDefault();
      copyResult();
    }
  });

  useEffect(() => {
    const listener = (event: KeyboardEvent) => onKeyDown(event);
    window.addEventListener("keydown", listener);
    return () => window.removeEventListener("keydown", listener);
  }, []);

  function renderBody() {
    if (selection === null) return null;
    if (needsPermission && !source) return <PermissionPrompt />;
    if (source && !allowed) return <ConsentNotice />;
    const problem = error ?? speech.error;
    return (
      <div className={`quick-result ${loading ? "loading" : ""}`}>
        {problem ? (
          <ErrorText error={problem} onRetry={error ? retry : undefined} />
        ) : (
          result?.text || (
            <span className="muted">{source ? t("translate.working") : t("translate.nothingSelected")}</span>
          )
        )}
        {result?.truncated && <p className="muted">{t("translate.truncated")}</p>}
      </div>
    );
  }

  return (
    <div className="shell quick-translate">
      <div className="drag-handle" data-tauri-drag-region />
      <header className="quick-header" data-tauri-drag-region>
        <LanguageSelect value={target} onChange={setTarget} />
        <button className="icon-button" title={t("translate.copy")} onClick={copyResult} disabled={!result?.text}>
          {copied ? <Check size={14} /> : <Copy size={14} />}
        </button>
        <button className="icon-button" title={t("common.close")} onClick={dismiss}>
          <X size={15} />
        </button>
      </header>

      {renderBody()}
      <ErrorBanner error={copyError ?? saveError} />

      {source && allowed && (
        <footer className="quick-speak">
          <SpeakButton
            label={t("translate.original")}
            speaking={speech.speakingKey === "source"}
            onClick={() => speech.toggle("source", source, sourceLanguage(source, result))}
          />
          {result?.text && (
            <SpeakButton
              label={t("translate.translation")}
              speaking={speech.speakingKey === "result"}
              onClick={() => speech.toggle("result", result.text, translatedLanguage(target, result))}
            />
          )}
        </footer>
      )}
    </div>
  );
}
