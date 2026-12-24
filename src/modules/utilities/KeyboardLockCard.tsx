import { useState } from "react";
import { Keyboard, Lock } from "lucide-react";
import { ErrorText } from "../../components/ErrorText";
import { PermissionPrompt } from "../../components/PermissionPrompt";
import { Segmented } from "../../components/Segmented";
import { useAccessibilityGranted } from "../../lib/accessibility";
import { toAppError, type AppError } from "../../lib/errors";
import { useTranslator } from "../../lib/preferences";
import { lockKeyboard } from "./api";

const MINUTES = [1, 2, 5];

export function KeyboardLockCard() {
  const t = useTranslator();
  const granted = useAccessibilityGranted();
  const [seconds, setSeconds] = useState(120);
  const [error, setError] = useState<AppError | null>(null);
  const durations = MINUTES.map((count) => ({ value: count * 60, label: t("duration.minutes", { count }) }));

  async function lock() {
    try {
      await lockKeyboard(seconds);
      setError(null);
    } catch (reason) {
      setError(toAppError(reason));
    }
  }

  return (
    <section className="utility-card">
      <header className="utility-header">
        <Keyboard size={18} />
        <div>
          <h3>{t("keylock.title")}</h3>
          <p>{t("keylock.body")}</p>
        </div>
      </header>
      {granted === false ? (
        <PermissionPrompt />
      ) : (
        <div className="utility-controls">
          <span className="muted">{t("keylock.autoUnlock")}</span>
          <Segmented options={durations} value={seconds} onChange={setSeconds} />
          <button className="primary-button small" onClick={lock}>
            <Lock size={13} /> {t("keylock.lock")}
          </button>
        </div>
      )}
      {error && (
        <p className="utility-error">
          <ErrorText error={error} />
        </p>
      )}
    </section>
  );
}
