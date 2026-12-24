import { useEffect, useState, type ReactNode } from "react";
import { invoke } from "@tauri-apps/api/core";
import { disable, enable, isEnabled } from "@tauri-apps/plugin-autostart";
import { Power } from "lucide-react";
import { modules } from "../modules/registry";
import { ShortcutSettings } from "./ShortcutSettings";
import type { Settings } from "./useSettings";

interface SettingsViewProps {
  settings: Settings;
  onToggleModule: (id: string, enabled: boolean) => void;
}

export function SettingsView({ settings, onToggleModule }: SettingsViewProps) {
  const [launchAtLogin, setLaunchAtLogin] = useState(false);

  useEffect(() => {
    isEnabled().then(setLaunchAtLogin).catch(() => setLaunchAtLogin(false));
  }, []);

  async function toggleLaunchAtLogin(next: boolean) {
    await (next ? enable() : disable());
    setLaunchAtLogin(await isEnabled());
  }

  return (
    <div className="settings">
      <section>
        <h2>Chung</h2>
        <Toggle
          label="Mở cùng macOS"
          hint="Tự chạy DevKit khi đăng nhập"
          checked={launchAtLogin}
          onChange={toggleLaunchAtLogin}
        />
      </section>

      <ShortcutSettings />

      <section>
        <h2>Module</h2>
        {modules.map((module) => (
          <Toggle
            key={module.id}
            icon={<module.icon size={15} />}
            label={module.name}
            hint={module.description}
            checked={!settings.disabledModules.includes(module.id)}
            onChange={(enabled) => onToggleModule(module.id, enabled)}
          />
        ))}
      </section>

      <button className="quit-button" onClick={() => invoke("quit_app")}>
        <Power size={14} /> Thoát DevKit
      </button>
    </div>
  );
}

interface ToggleProps {
  label: string;
  hint: string;
  checked: boolean;
  icon?: ReactNode;
  onChange: (checked: boolean) => void;
}

function Toggle({ label, hint, checked, icon, onChange }: ToggleProps) {
  return (
    <label className="setting-row clickable">
      <div className="setting-text">
        {icon && <span className="setting-icon">{icon}</span>}
        <div>
          <div className="setting-label">{label}</div>
          <div className="setting-hint">{hint}</div>
        </div>
      </div>
      <input
        type="checkbox"
        className="switch"
        checked={checked}
        onChange={(event) => onChange(event.target.checked)}
      />
    </label>
  );
}
