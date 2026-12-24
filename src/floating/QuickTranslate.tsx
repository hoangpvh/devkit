import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Check, Copy, ShieldCheck, X } from "lucide-react";
import { useTauriEvent } from "../lib/useTauriEvent";
import { useTransientFlag } from "../lib/useTransientFlag";
import { requestPastePermission } from "../modules/clipboard/api";
import { TRANSLATE_PENDING_EVENT, takePendingTranslation } from "../modules/translate/api";
import { LanguageSelect } from "../modules/translate/TranslateView";
import { SpeakButton } from "../modules/translate/SpeakButton";
import { stopSpeaking, useSpeech } from "../modules/translate/speech";
import { sourceLanguage, translatedLanguage, useTranslation } from "../modules/translate/useTranslation";

const COPIED_MS = 1200;

function dismiss() {
  stopSpeaking();
  invoke("floating_dismiss", { label: "translator" });
}

export function QuickTranslate() {
  const [source, setSource] = useState("");
  const [needsPermission, setNeedsPermission] = useState(false);
  const { target, setTarget, result, error, loading } = useTranslation(source, 0);
  const [copied, flashCopied] = useTransientFlag(COPIED_MS);
  const speech = useSpeech();

  const loadPending = useCallback(async () => {
    const pending = await takePendingTranslation();
    if (!pending) return;
    stopSpeaking();
    setNeedsPermission(pending.needsPermission);
    setSource(pending.text ?? "");
  }, []);

  useEffect(() => {
    loadPending();
  }, [loadPending]);
  useTauriEvent(TRANSLATE_PENDING_EVENT, loadPending);

  useEffect(() => {
    const unlisten = getCurrentWindow().onFocusChanged(({ payload: focused }) => {
      if (!focused) stopSpeaking();
    });
    return () => {
      unlisten.then((dispose) => dispose());
    };
  }, []);

  const copyResult = useCallback(async () => {
    if (!result?.text) return;
    await navigator.clipboard.writeText(result.text);
    flashCopied();
  }, [result, flashCopied]);

  useEffect(() => {
    function onKeyDown(event: KeyboardEvent) {
      if (event.key === "Escape") {
        event.preventDefault();
        dismiss();
      } else if (event.key === "c" && event.metaKey && !window.getSelection()?.toString()) {
        event.preventDefault();
        copyResult();
      }
    }
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [copyResult]);

  return (
    <div className="shell quick-translate">
      <div className="drag-handle" data-tauri-drag-region />
      <header className="quick-header" data-tauri-drag-region>
        <LanguageSelect value={target} onChange={setTarget} />
        <button className="icon-button" title="Copy bản dịch (⌘C)" onClick={copyResult} disabled={!result?.text}>
          {copied ? <Check size={14} /> : <Copy size={14} />}
        </button>
        <button className="icon-button" title="Đóng (Esc)" onClick={dismiss}>
          <X size={15} />
        </button>
      </header>

      {needsPermission && !source ? (
        <div className="quick-permission">
          <p>DevKit cần quyền Trợ năng để đọc chữ bạn đang bôi đen.</p>
          <button className="primary-button small" onClick={() => requestPastePermission()}>
            <ShieldCheck size={14} /> Cấp quyền
          </button>
        </div>
      ) : (
        <div className={`quick-result ${loading ? "loading" : ""}`}>
          {error || speech.error ? (
            <span className="error-text">{error ?? speech.error}</span>
          ) : (
            result?.text || <span className="muted">{source ? "Đang dịch…" : "Không thấy đoạn bôi đen"}</span>
          )}
        </div>
      )}

      {source && (
        <footer className="quick-speak">
          <SpeakButton
            label="Câu gốc"
            speaking={speech.speakingKey === "source"}
            onClick={() => speech.toggle("source", source, sourceLanguage(source, result))}
          />
          {result?.text && (
            <SpeakButton
              label="Bản dịch"
              speaking={speech.speakingKey === "result"}
              onClick={() => speech.toggle("result", result.text, translatedLanguage(target, result))}
            />
          )}
        </footer>
      )}
    </div>
  );
}
