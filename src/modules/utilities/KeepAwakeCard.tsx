import { useEffect, useState } from "react";
import { Coffee } from "lucide-react";
import { ErrorText } from "../../components/ErrorText";
import { Segmented } from "../../components/Segmented";
import { toAppError, type AppError } from "../../lib/errors";
import { countdown } from "../../lib/format";
import { useTranslator } from "../../lib/preferences";
import { useSecondsUntil } from "../../lib/useSecondsUntil";
import { useTauriEvent } from "../../lib/useTauriEvent";
import { AWAKE_CHANGED_EVENT, awakeStatus, startAwake, stopAwake, type AwakeStatus } from "./api";

export function KeepAwakeCard() {
  const t = useTranslator();
  const [status, setStatus] = useState<AwakeStatus | null>(null);
  const [minutes, setMinutes] = useState<number | null>(60);
  const [keepDisplayOn, setKeepDisplayOn] = useState(true);
  const [error, setError] = useState<AppError | null>(null);
  const secondsLeft = useSecondsUntil(status?.endsAtMs);
  const active = status?.active ?? false;

  const durations: { value: number | null; label: string }[] = [
    { value: 30, label: t("duration.minutes", { count: 30 }) },
    { value: 60, label: t("duration.hours", { count: 1 }) },
    { value: 120, label: t("duration.hours", { count: 2 }) },
    { value: null, label: t("duration.always") },
  ];

  useEffect(() => {
    awakeStatus().then(setStatus);
  }, []);
  useTauriEvent<AwakeStatus>(AWAKE_CHANGED_EVENT, setStatus);

  async function toggle() {
    try {
      setStatus(active ? await stopAwake() : await startAwake(minutes, keepDisplayOn));
      setError(null);
    } catch (reason) {
      setError(toAppError(reason));
    }
  }

  function describeState() {
    if (!active) return t("awake.off");
    const remaining =
      secondsLeft === null ? t("awake.unlimited") : t("awake.remaining", { time: countdown(secondsLeft) });
    return t(status?.keepDisplayOn ? "awake.onWithDisplay" : "awake.on", { remaining });
  }

  return (
    <section className={`utility-card ${active ? "on" : ""}`}>
      <header className="utility-header">
        <Coffee size={18} />
        <div>
          <h3>{t("awake.title")}</h3>
          <p>{t("awake.body")}</p>
        </div>
      </header>
      <div className="utility-status">{describeState()}</div>
      <div className="utility-controls">
        {!active && <Segmented options={durations} value={minutes} onChange={setMinutes} />}
        <button className={active ? "secondary-button small" : "primary-button small"} onClick={toggle}>
          {active ? t("awake.turnOff") : t("awake.turnOn")}
        </button>
      </div>
      {!active && (
        <label className="checkbox utility-option">
          <input type="checkbox" checked={keepDisplayOn} onChange={(event) => setKeepDisplayOn(event.target.checked)} />
          {t("awake.keepDisplay")}
        </label>
      )}
      {error && (
        <p className="utility-error">
          <ErrorText error={error} />
        </p>
      )}
    </section>
  );
}
