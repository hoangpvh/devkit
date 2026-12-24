import { useEffect, useEffectEvent, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Settings2 } from "lucide-react";
import { ErrorBanner } from "./components/ErrorText";
import { usePreferences } from "./lib/preferences";
import { modules } from "./modules/registry";
import { Onboarding } from "./onboarding/Onboarding";
import { SettingsView } from "./settings/SettingsView";
import { UpdateNotice } from "./updates/UpdateNotice";
import { useUpdates } from "./updates/useUpdates";

const LAST_MODULE_KEY = "devkit.lastModule";

export default function App() {
  const { preferences } = usePreferences();
  return preferences.onboarded ? <Toolkit /> : <Onboarding />;
}

function Toolkit() {
  const { preferences, saveError, t } = usePreferences();
  const [lastModule, setLastModule] = useState(() => localStorage.getItem(LAST_MODULE_KEY));
  const [settingsOpen, setSettingsOpen] = useState(false);
  const updates = useUpdates();

  const enabledModules = modules.filter((module) => !preferences.disabledModules.includes(module.id));
  const inSettings = settingsOpen || enabledModules.length === 0;
  const activeModule = inSettings
    ? undefined
    : (enabledModules.find((module) => module.id === lastModule) ?? enabledModules[0]);

  function showModule(id: string) {
    localStorage.setItem(LAST_MODULE_KEY, id);
    setLastModule(id);
    setSettingsOpen(false);
  }

  const onEscape = useEffectEvent(() => {
    if (inSettings && enabledModules.length > 0) setSettingsOpen(false);
    else void getCurrentWindow().hide();
  });

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => event.key === "Escape" && onEscape();
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  return (
    <div className="shell">
      <header className="topbar">
        <nav className="tabs">
          {enabledModules.map((module) => {
            const active = activeModule?.id === module.id;
            const name = t(module.nameKey);
            return (
              <button
                key={module.id}
                className={`tab ${active ? "active" : ""}`}
                aria-current={active ? "page" : undefined}
                aria-label={name}
                onClick={() => showModule(module.id)}
                title={`${name}: ${t(module.descriptionKey)}`}
              >
                <module.icon size={15} />
                {active && <span>{name}</span>}
              </button>
            );
          })}
        </nav>
        <button
          className={`icon-button ${inSettings ? "active" : ""}`}
          aria-pressed={inSettings}
          onClick={() => setSettingsOpen(!inSettings)}
          title={t("app.settings")}
        >
          <Settings2 size={15} />
        </button>
      </header>

      <UpdateNotice updates={updates} />
      <ErrorBanner error={saveError} />

      <main className="content">
        {activeModule ? <activeModule.View key={activeModule.id} /> : <SettingsView updates={updates} />}
      </main>
    </div>
  );
}
