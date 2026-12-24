import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { disable, enable, isEnabled } from "@tauri-apps/plugin-autostart";
import { Power } from "lucide-react";
import { ErrorText } from "../components/ErrorText";
import { Toggle } from "../components/Toggle";
import { usePreferences, type ModuleId } from "../lib/preferences";
import { useTransientError } from "../lib/useTransientError";
import { modules } from "../modules/registry";
import type { useUpdates } from "../updates/useUpdates";
import { AboutSettings } from "./AboutSettings";
import { LanguagePicker } from "./LanguagePicker";
import { PrivacySettings } from "./PrivacySettings";
import { ShortcutSettings } from "./ShortcutSettings";
import { UpdateSettings } from "./UpdateSettings";

export function SettingsView({ updates }: { updates: ReturnType<typeof useUpdates> }) {
  const { preferences, t, update } = usePreferences();
  const { disabledModules } = preferences;

  function setModuleEnabled(id: ModuleId, enabled: boolean) {
    const others = disabledModules.filter((disabled) => disabled !== id);
    update({ disabledModules: enabled ? others : [...others, id] });
  }

  return (
    <div className="settings">
      <section>
        <h2>{t("settings.general")}</h2>
        <div className="setting-row">
          <div className="setting-label">{t("settings.language")}</div>
          <LanguagePicker />
        </div>
        <LaunchAtLogin />
      </section>

      <ShortcutSettings />
      <PrivacySettings />

      <section>
        <h2>{t("settings.modules")}</h2>
        <p className="setting-note">{t("settings.modulesHint")}</p>
        {modules.map((module) => (
          <Toggle
            key={module.id}
            icon={<module.icon size={15} />}
            label={t(module.nameKey)}
            hint={t(module.descriptionKey)}
            checked={!disabledModules.includes(module.id)}
            onChange={(enabled) => setModuleEnabled(module.id, enabled)}
          />
        ))}
      </section>

      <UpdateSettings updates={updates} />
      <AboutSettings />

      <button className="quit-button" onClick={() => void invoke("quit_app")}>
        <Power size={14} /> {t("settings.quit")}
      </button>
    </div>
  );
}

function LaunchAtLogin() {
  const { t } = usePreferences();
  const [launchAtLogin, setLaunchAtLogin] = useState(false);
  const { error, attempt } = useTransientError();

  useEffect(() => {
    isEnabled()
      .then(setLaunchAtLogin)
      .catch(() => setLaunchAtLogin(false));
  }, []);

  function toggle(next: boolean) {
    void attempt((next ? enable() : disable()).then(isEnabled).then(setLaunchAtLogin));
  }

  return (
    <Toggle
      label={t("settings.launchAtLogin")}
      hint={error ? <ErrorText error={error} /> : t("settings.launchAtLoginHint")}
      checked={launchAtLogin}
      onChange={toggle}
    />
  );
}
