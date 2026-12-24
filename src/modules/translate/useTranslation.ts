import { useCallback, useEffect, useRef, useState } from "react";
import { translateAuto, type Translation } from "./api";

const TARGET_STORAGE_KEY = "devkit.translate.target";
const DEBOUNCE_MS = 500;

export const LANGUAGES: Record<string, string> = {
  auto: "Tự động (Việt ↔ Anh)",
  vi: "Tiếng Việt",
  en: "English",
  ja: "日本語",
  ko: "한국어",
  "zh-CN": "中文",
};

const DETECTED_NAMES: Record<string, string> = {
  vi: "tiếng Việt",
  en: "tiếng Anh",
  ja: "tiếng Nhật",
  ko: "tiếng Hàn",
  "zh-CN": "tiếng Trung",
};

export function detectedLanguageName(code: string | undefined): string | null {
  return code ? DETECTED_NAMES[code] ?? code : null;
}

const VIETNAMESE_LETTERS = /[ăâđêôơưàáạảãầấậẩẫằắặẳẵèéẹẻẽềếệểễìíịỉĩòóọỏõồốộổỗờớợởỡùúụủũừứựửữỳýỵỷỹ]/i;

export function sourceLanguage(source: string, result: Translation | null): string {
  if (result?.detected) return result.detected;
  return VIETNAMESE_LETTERS.test(source) ? "vi" : "en";
}

export function translatedLanguage(target: string, result: Translation | null): string {
  if (target !== "auto") return target;
  return result?.detected.startsWith("vi") ? "en" : "vi";
}

export function useTranslation(source: string, debounceMs = DEBOUNCE_MS) {
  const [target, setTarget] = useState(() => localStorage.getItem(TARGET_STORAGE_KEY) ?? "auto");
  const [result, setResult] = useState<Translation | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);
  const requestId = useRef(0);

  const run = useCallback(async (text: string, language: string) => {
    const id = ++requestId.current;
    if (!text.trim()) {
      setResult(null);
      setError(null);
      setLoading(false);
      return;
    }
    setLoading(true);
    try {
      const translation = await translateAuto(text, language);
      if (id === requestId.current) {
        setResult(translation);
        setError(null);
      }
    } catch (reason) {
      if (id === requestId.current) setError(String(reason));
    } finally {
      if (id === requestId.current) setLoading(false);
    }
  }, []);

  useEffect(() => {
    localStorage.setItem(TARGET_STORAGE_KEY, target);
    requestId.current += 1;
    setResult(null);
    setError(null);
    setLoading(Boolean(source.trim()));
    const timer = window.setTimeout(() => run(source, target), debounceMs);
    return () => window.clearTimeout(timer);
  }, [source, target, debounceMs, run]);

  const retry = () => run(source, target);

  return { target, setTarget, result, error, loading, retry };
}
