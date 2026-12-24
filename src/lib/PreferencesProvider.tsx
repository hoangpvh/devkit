import { useCallback, useEffect, useMemo, useState, type ReactNode } from "react";
import { invoke } from "@tauri-apps/api/core";
import { createTranslator } from "../i18n/messages";
import { takeLegacyDisabledModules } from "./legacySettings";
import { PreferencesContext, type Preferences, type PreferencesPatch } from "./preferences";
import { useTauriEvent } from "./useTauriEvent";
import { useTransientError } from "./useTransientError";

const CHANGED_EVENT = "preferences://changed";

const savePreferences = (patch: PreferencesPatch) => invoke<Preferences>("preferences_update", { patch });

async function loadPreferences(): Promise<Preferences> {
  const disabledModules = takeLegacyDisabledModules();
  if (disabledModules) await savePreferences({ disabledModules }).catch(() => undefined);
  return invoke<Preferences>("preferences_get");
}

export function PreferencesProvider({ children }: { children: ReactNode }) {
  const [preferences, setPreferences] = useState<Preferences | null>(null);
  const { error: saveError, attempt } = useTransientError();

  useEffect(() => {
    void loadPreferences().then(setPreferences);
  }, []);
  useTauriEvent<Preferences>(CHANGED_EVENT, setPreferences);

  const language = preferences?.resolvedLanguage;
  useEffect(() => {
    if (language) document.documentElement.lang = language;
  }, [language]);

  const update = useCallback(
    (patch: PreferencesPatch) => void attempt(savePreferences(patch).then(setPreferences)),
    [attempt],
  );
  const t = useMemo(() => createTranslator(language ?? "en"), [language]);
  const value = useMemo(
    () => preferences && { preferences, update, saveError, t },
    [preferences, update, saveError, t],
  );

  if (!value) return null;
  return <PreferencesContext value={value}>{children}</PreferencesContext>;
}
