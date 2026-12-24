import { useState } from "react";
import { Check, Copy, Eraser } from "lucide-react";
import { useTransientFlag } from "../../lib/useTransientFlag";
import { QuotaFooter } from "./QuotaFooter";
import { SpeakButton } from "./SpeakButton";
import { useSpeech } from "./speech";
import { LANGUAGES, detectedLanguageName, sourceLanguage, translatedLanguage, useTranslation } from "./useTranslation";

const COPIED_MS = 1200;

export function TranslateView() {
  const [source, setSource] = useState("");
  const { target, setTarget, result, error, loading, retry } = useTranslation(source);
  const [copied, flashCopied] = useTransientFlag(COPIED_MS);
  const speech = useSpeech();

  async function copyResult() {
    if (!result) return;
    await navigator.clipboard.writeText(result.text);
    flashCopied();
  }

  const detectedName = detectedLanguageName(result?.detected);

  return (
    <div className="module translate">
      <div className="translate-pane">
        <textarea
          autoFocus
          className="translate-input"
          placeholder="Nhập hoặc dán văn bản… (hoặc bôi đen chữ ở bất kỳ đâu rồi bấm icon DevKit hiện ra)"
          value={source}
          onChange={(event) => setSource(event.target.value)}
        />
        <div className="translate-bar">
          <span className="muted">{detectedName ? `Phát hiện: ${detectedName}` : " "}</span>
          {source && (
            <span className="translate-actions">
              <SpeakButton
                label="Đọc"
                speaking={speech.speakingKey === "source"}
                onClick={() => speech.toggle("source", source, sourceLanguage(source, result))}
              />
              <button className="icon-button" title="Xoá" onClick={() => setSource("")}>
                <Eraser size={13} />
              </button>
            </span>
          )}
        </div>
      </div>

      <div className="translate-target">
        <span className="muted">Dịch sang</span>
        <LanguageSelect value={target} onChange={setTarget} />
      </div>

      <div className={`translate-pane result ${loading ? "loading" : ""}`}>
        <div className="translate-output">
          {error ? (
            <span className="error-text">{error}</span>
          ) : (
            result?.text || <span className="muted">{loading ? "Đang dịch…" : "Bản dịch sẽ hiện ở đây"}</span>
          )}
        </div>
        <div className="translate-bar">
          <span className={speech.error ? "error-text" : "muted"}>{speech.error ?? " "}</span>
          {result?.text && (
            <span className="translate-actions">
              <SpeakButton
                label="Đọc"
                speaking={speech.speakingKey === "result"}
                onClick={() => speech.toggle("result", result.text, translatedLanguage(target, result))}
              />
              <button className="icon-button" title="Copy bản dịch" onClick={copyResult}>
                {copied ? <Check size={13} /> : <Copy size={13} />}
              </button>
            </span>
          )}
        </div>
      </div>

      <QuotaFooter onEmailChanged={() => error && retry()} />
    </div>
  );
}

export function LanguageSelect({ value, onChange }: { value: string; onChange: (value: string) => void }) {
  return (
    <select className="language-select" value={value} onChange={(event) => onChange(event.target.value)}>
      {Object.entries(LANGUAGES).map(([code, label]) => (
        <option key={code} value={code}>
          {label}
        </option>
      ))}
    </select>
  );
}
