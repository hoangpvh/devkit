import { useEffect, useRef } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Settings2 } from "lucide-react";
import { modules } from "./modules/registry";
import { SettingsView } from "./settings/SettingsView";
import { useSettings } from "./settings/useSettings";

const SETTINGS_VIEW = "settings";

export default function App() {
  const { settings, update, setModuleEnabled } = useSettings();
  const lastModuleRef = useRef<string | null>(null);

  const enabledModules = modules.filter((module) => !settings.disabledModules.includes(module.id));
  const inSettings = settings.lastView === SETTINGS_VIEW || enabledModules.length === 0;
  const activeModule = inSettings
    ? undefined
    : enabledModules.find((module) => module.id === settings.lastView) ?? enabledModules[0];

  if (activeModule) lastModuleRef.current = activeModule.id;

  const showView = (view: string) => update({ lastView: view });

  useEffect(() => {
    for (const module of modules) {
      module.onEnabledChange?.(!settings.disabledModules.includes(module.id));
    }
  }, [settings.disabledModules]);

  useEffect(() => {
    function onKeyDown(event: KeyboardEvent) {
      if (event.key !== "Escape") return;
      if (inSettings && lastModuleRef.current) showView(lastModuleRef.current);
      else getCurrentWindow().hide();
    }
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  });

  return (
    <div className="shell">
      <header className="topbar">
        <nav className="tabs">
          {enabledModules.map((module) => {
            const active = activeModule?.id === module.id;
            return (
              <button
                key={module.id}
                className={`tab ${active ? "active" : ""}`}
                onClick={() => showView(module.id)}
                title={`${module.name}: ${module.description}`}
              >
                <module.icon size={15} />
                {active && <span>{module.name}</span>}
              </button>
            );
          })}
        </nav>
        <button
          className={`icon-button ${inSettings ? "active" : ""}`}
          onClick={() => (inSettings && lastModuleRef.current ? showView(lastModuleRef.current) : showView(SETTINGS_VIEW))}
          title="Cài đặt"
        >
          <Settings2 size={15} />
        </button>
      </header>

      <main className="content">
        {activeModule ? (
          <activeModule.View key={activeModule.id} />
        ) : (
          <SettingsView settings={settings} onToggleModule={setModuleEnabled} />
        )}
      </main>
    </div>
  );
}
