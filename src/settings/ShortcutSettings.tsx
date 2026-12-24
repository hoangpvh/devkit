import { useEffect, useState, type KeyboardEvent } from "react";
import { TriangleAlert } from "lucide-react";
import { ErrorText } from "../components/ErrorText";
import type { Translator } from "../i18n/messages";
import { toAppError, type AppError } from "../lib/errors";
import { usePreferences } from "../lib/preferences";
import {
  acceleratorFromEvent,
  formatAccelerator,
  isModifierKey,
  listShortcuts,
  resetShortcuts,
  setShortcut,
  suspendShortcuts,
  type Binding,
  type ShortcutAction,
} from "../lib/shortcuts";

function recorderHint(t: Translator, binding: Binding): string {
  if (!binding.available) return t("settings.shortcutOff");
  return binding.registered ? t("settings.shortcutChange") : t("settings.shortcutBusy");
}

export function ShortcutSettings() {
  const { preferences, t } = usePreferences();
  const [bindings, setBindings] = useState<Binding[]>([]);
  const [recording, setRecording] = useState<ShortcutAction | null>(null);
  const [error, setError] = useState<AppError | null>(null);

  useEffect(() => {
    void listShortcuts().then(setBindings);
  }, [preferences.disabledModules]);

  useEffect(() => {
    if (!recording) return;
    void suspendShortcuts(true);
    return () => {
      void suspendShortcuts(false);
    };
  }, [recording]);

  async function applyChange(change: Promise<Binding[]>) {
    try {
      setBindings(await change);
      setError(null);
    } catch (reason) {
      setError(toAppError(reason));
    }
  }

  function onRecordKey(event: KeyboardEvent, action: ShortcutAction) {
    event.preventDefault();
    event.stopPropagation();
    if (event.key === "Escape") {
      setRecording(null);
      return;
    }
    if (isModifierKey(event)) return;
    setRecording(null);
    const accelerator = acceleratorFromEvent(event);
    if (!accelerator) {
      setError({ code: "shortcutInvalid" });
      return;
    }
    void applyChange(setShortcut(action, accelerator));
  }

  return (
    <section>
      <h2>
        {t("settings.shortcuts")}
        <button className="link-button reset-link" onClick={() => applyChange(resetShortcuts())}>
          {t("settings.shortcutsReset")}
        </button>
      </h2>
      {bindings.map((binding) => {
        const isRecording = recording === binding.action;
        return (
          <div key={binding.action} className={`setting-row ${binding.available ? "" : "unavailable"}`}>
            <div>
              <div className="setting-label">{t(`shortcut.${binding.action}`)}</div>
              <div className="setting-hint">{t(`shortcut.${binding.action}Hint`)}</div>
            </div>
            <button
              className={`shortcut-recorder ${isRecording ? "recording" : ""}`}
              onClick={() => setRecording(isRecording ? null : binding.action)}
              onKeyDown={(event) => isRecording && onRecordKey(event, binding.action)}
              onBlur={() => isRecording && setRecording(null)}
              title={recorderHint(t, binding)}
            >
              {isRecording ? t("settings.shortcutRecording") : formatAccelerator(binding.accelerator)}
              {binding.available && !binding.registered && !isRecording && (
                <TriangleAlert size={12} className="warn-icon" />
              )}
            </button>
          </div>
        );
      })}
      {error && (
        <div className="banner error inline">
          <ErrorText error={error} />
        </div>
      )}
    </section>
  );
}
