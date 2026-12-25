import { isWindows } from "../lib/platform";
import { en } from "./en";
import { vi } from "./vi";
import { windowsMessages } from "./windows";

export type MessageKey = keyof typeof en;
export type Language = "en" | "vi";
export type MessageParams = Record<string, string | number>;

type PluralSuffix<Key> = Key extends `${infer Base}.other` ? Base : never;
export type PluralKey = PluralSuffix<MessageKey>;

export interface Translator {
  (key: MessageKey, params?: MessageParams): string;
  plural: (key: PluralKey, count: number) => string;
  language: Language;
}

const MESSAGES: Record<Language, Record<MessageKey, string>> = { en, vi };

function fill(message: string, params: MessageParams): string {
  return message.replace(/\{(\w+)\}/g, (placeholder, name: string) => String(params[name] ?? placeholder));
}

export function createTranslator(language: Language): Translator {
  const messages = isWindows() ? { ...MESSAGES[language], ...windowsMessages[language] } : MESSAGES[language];
  const plurals = new Intl.PluralRules(language);
  const numbers = new Intl.NumberFormat(language);
  const t = (key: MessageKey, params: MessageParams = {}) => fill(messages[key], params);
  return Object.assign(t, {
    language,
    plural: (key: PluralKey, count: number) => {
      const form = plurals.select(count) === "one" ? "one" : "other";
      return t(`${key}.${form}` as MessageKey, { count: numbers.format(count) });
    },
  });
}
