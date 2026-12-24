import { useCallback, useEffect, useMemo, useState, type ReactNode } from "react";
import { invoke } from "@tauri-apps/api/core";
import { createTranslator } from "../i18n/messages";
import { takeLegacyDisabledModules } from "./legacySettings";
import { PreferencesContext, type Preferences, type PreferencesPatch } from "./preferences";
import { useTauriEvent } from "./useTauriEvent";

const CHANGED_EVENT = "preferences://changed";

const savePreferences = (patch: PreferencesPatch) => invoke<Preferences>("preferences_update", { patch });

async function loadPreferences(): Promise<Preferences> {
  const disabledModules = takeLegacyDisabledModules();
  return disabledModules ? savePreferences({ disabledModules }) : invoke<Preferences>("preferences_get");
}

export function PreferencesProvider({ children }: { children: ReactNode }) {
  const [preferences, setPreferences] = useState<Preferences | null>(null);

  useEffect(() => {
    loadPreferences().then(setPreferences);
  }, []);
  useTauriEvent<Preferences>(CHANGED_EVENT, setPreferences);

  const language = preferences?.resolvedLanguage;
  useEffect(() => {
    if (language) document.documentElement.lang = language;
  }, [language]);

  const update = useCallback(async (patch: PreferencesPatch) => setPreferences(await savePreferences(patch)), []);
  const t = useMemo(() => createTranslator(language ?? "en"), [language]);
  const value = useMemo(() => preferences && { preferences, update, t }, [preferences, update, t]);

  if (!value) return null;
  return <PreferencesContext value={value}>{children}</PreferencesContext>;
}
