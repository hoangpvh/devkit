import { createContext, useContext } from "react";
import type { Language, Translator } from "../i18n/messages";
import type { AppError } from "./errors";

export type ModuleId = "ports" | "system" | "clipboard" | "translate" | "utilities";
export type LanguageChoice = "system" | Language;

export interface Preferences {
  language: LanguageChoice;
  resolvedLanguage: Language;
  disabledModules: ModuleId[];
  selectionBubble: boolean;
  translationConsent: boolean;
  checkForUpdates: boolean;
  onboarded: boolean;
}

export type PreferencesPatch = Partial<Omit<Preferences, "resolvedLanguage">>;

interface PreferencesContextValue {
  preferences: Preferences;
  update: (patch: PreferencesPatch) => void;
  saveError: AppError | null;
  t: Translator;
}

export const PreferencesContext = createContext<PreferencesContextValue | null>(null);

export function usePreferences(): PreferencesContextValue {
  const value = useContext(PreferencesContext);
  if (!value) throw new Error("usePreferences needs a PreferencesProvider");
  return value;
}

export const useTranslator = () => usePreferences().t;
