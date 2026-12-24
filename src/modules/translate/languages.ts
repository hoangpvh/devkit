import type { MessageKey, Translator } from "../../i18n/messages";
import type { Translation } from "./api";

export const AUTO = "auto";

export const TARGET_LANGUAGES: Record<string, string> = {
  vi: "Tiếng Việt",
  en: "English",
  ja: "日本語",
  ko: "한국어",
  "zh-CN": "中文",
};

const VIETNAMESE_LETTERS = /[ăâđêôơưàáạảãầấậẩẫằắặẳẵèéẹẻẽềếệểễìíịỉĩòóọỏõồốộổỗờớợởỡùúụủũừứựửữỳýỵỷỹ]/i;

const isVietnamese = (code: string | undefined) => code?.startsWith("vi") ?? false;

export function looksVietnamese(text: string): boolean {
  return VIETNAMESE_LETTERS.test(text);
}

export function detectedLanguageName(t: Translator, code: string | undefined): string | null {
  if (!code) return null;
  return code in TARGET_LANGUAGES ? t(`translate.lang.${code}` as MessageKey) : code;
}

export function sourceLanguage(source: string, result: Translation | null): string {
  if (result?.detected) return result.detected;
  return looksVietnamese(source) ? "vi" : "en";
}

export function translatedLanguage(target: string, result: Translation | null): string {
  if (target !== AUTO) return target;
  return isVietnamese(result?.detected) ? "en" : "vi";
}
