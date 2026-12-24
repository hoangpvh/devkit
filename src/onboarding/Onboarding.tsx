import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Check, ClipboardList, Keyboard, Languages, TriangleAlert } from "lucide-react";
import { ErrorBanner } from "../components/ErrorText";
import { PermissionButtons } from "../components/PermissionPrompt";
import { Toggle } from "../components/Toggle";
import { useAccessibilityGranted } from "../lib/accessibility";
import { isWindows } from "../lib/platform";
import { usePreferences } from "../lib/preferences";
import { formatAccelerator, useShortcut } from "../lib/shortcuts";
import { LanguagePicker } from "../settings/LanguagePicker";
import { useUpdatesSupported } from "../updates/useUpdates";
import { MenuBarPicture } from "./MenuBarPicture";
import { TaskbarPicture } from "./TaskbarPicture";

const MAC_STEPS = [WhereItLives, AccessibilityStep, PrivacyStep];
const WINDOWS_STEPS = [WhereItLives, PrivacyStep];

export function Onboarding() {
  const { saveError, t, update } = usePreferences();
  const [step, setStep] = useState(0);
  const steps = isWindows() ? WINDOWS_STEPS : MAC_STEPS;
  const Step = steps[step];
  const isLast = step === steps.length - 1;

  return (
    <div className="shell onboarding">
      <header className="onboarding-header">
        <img src="/devkit-icon.png" alt="" width={36} height={36} />
        <span className="muted">{t("welcome.step", { current: step + 1, total: steps.length })}</span>
        <LanguagePicker />
      </header>
      <main className="onboarding-body">
        <Step />
      </main>
      <ErrorBanner error={saveError} />
      <footer className="onboarding-footer">
        {step > 0 && (
          <button className="secondary-button" onClick={() => setStep(step - 1)}>
            {t("common.back")}
          </button>
        )}
        <button className="primary-button" onClick={() => (isLast ? update({ onboarded: true }) : setStep(step + 1))}>
          {isLast ? t("welcome.done") : t("common.next")}
        </button>
      </footer>
    </div>
  );
}

function WhereItLives() {
  const { t } = usePreferences();
  const binding = useShortcut("togglePopover");
  const shortcut = binding && formatAccelerator(binding.accelerator);
  const [temporary, setTemporary] = useState(false);

  useEffect(() => {
    void invoke<boolean>("installed_temporarily").then(setTemporary);
  }, []);

  return (
    <>
      <h1>{t("welcome.title")}</h1>
      {isWindows() ? <TaskbarPicture /> : <MenuBarPicture />}
      <p>{t("welcome.body")}</p>
      {shortcut && <p>{t(binding.registered ? "welcome.shortcut" : "welcome.shortcutBusy", { shortcut })}</p>}
      <p className="muted">{t("welcome.hiddenIcon")}</p>
      {temporary && (
        <p className="onboarding-warning" role="alert">
          <TriangleAlert size={16} /> {t("welcome.moveFirst")}
        </p>
      )}
    </>
  );
}

function AccessibilityStep() {
  const { t } = usePreferences();
  const granted = useAccessibilityGranted();

  return (
    <>
      <h1>{t("welcome.accessTitle")}</h1>
      <p>{t("welcome.accessBody")}</p>
      <ul className="onboarding-list">
        <li>
          <ClipboardList size={16} /> {t("welcome.accessPaste")}
        </li>
        <li>
          <Languages size={16} /> {t("welcome.accessSelect")}
        </li>
        <li>
          <Keyboard size={16} /> {t("welcome.accessLock")}
        </li>
      </ul>
      <p className="muted">{t("welcome.accessPromise")}</p>
      {granted ? (
        <p className="permission-granted" role="status">
          <Check size={16} /> {t("permission.granted")}
        </p>
      ) : (
        <PermissionButtons />
      )}
    </>
  );
}

function PrivacyStep() {
  const { preferences, t, update } = usePreferences();
  const { disabledModules } = preferences;
  const updatesSupported = useUpdatesSupported();
  const savesClipboard = !disabledModules.includes("clipboard");

  function setSavesClipboard(enabled: boolean) {
    const others = disabledModules.filter((id) => id !== "clipboard");
    update({ disabledModules: enabled ? others : [...others, "clipboard"] });
  }

  return (
    <>
      <h1>{t("welcome.privacyTitle")}</h1>
      <Toggle
        label={t("welcome.clipboard")}
        hint={t("welcome.clipboardHint")}
        checked={savesClipboard}
        onChange={setSavesClipboard}
      />
      {updatesSupported && (
        <Toggle
          label={t("welcome.updates")}
          hint={t("welcome.updatesHint")}
          checked={preferences.checkForUpdates}
          onChange={(checkForUpdates) => update({ checkForUpdates })}
        />
      )}
      <div className="setting-row">
        <div>
          <div className="setting-label">{t("welcome.translate")}</div>
          <div className="setting-hint">{t("welcome.translateHint")}</div>
        </div>
      </div>
    </>
  );
}
