import { useCallback, useEffect, useState } from "react";

const STORAGE_KEY = "devkit.settings";

export interface Settings {
  disabledModules: string[];
  lastView: string | null;
}

const defaultSettings: Settings = { disabledModules: [], lastView: null };

function loadSettings(): Settings {
  try {
    const stored = localStorage.getItem(STORAGE_KEY);
    return stored ? { ...defaultSettings, ...JSON.parse(stored) } : defaultSettings;
  } catch {
    return defaultSettings;
  }
}

export function useSettings() {
  const [settings, setSettings] = useState<Settings>(loadSettings);

  useEffect(() => {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(settings));
  }, [settings]);

  const update = useCallback((patch: Partial<Settings>) => {
    setSettings((current) => ({ ...current, ...patch }));
  }, []);

  const setModuleEnabled = useCallback((id: string, enabled: boolean) => {
    setSettings((current) => ({
      ...current,
      disabledModules: enabled
        ? current.disabledModules.filter((disabled) => disabled !== id)
        : [...current.disabledModules, id],
    }));
  }, []);

  return { settings, update, setModuleEnabled };
}
