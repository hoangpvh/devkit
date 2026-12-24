import { useEffect, useState } from "react";
import { Coffee } from "lucide-react";
import { countdown } from "../../lib/format";
import { useSecondsUntil } from "../../lib/useSecondsUntil";
import { useTauriEvent } from "../../lib/useTauriEvent";
import { AWAKE_CHANGED_EVENT, awakeStatus, startAwake, stopAwake, type AwakeStatus } from "./api";
import { Segmented } from "./Segmented";

const DURATIONS: { value: number | null; label: string }[] = [
  { value: 30, label: "30 phút" },
  { value: 60, label: "1 giờ" },
  { value: 120, label: "2 giờ" },
  { value: null, label: "Luôn" },
];

export function KeepAwakeCard() {
  const [status, setStatus] = useState<AwakeStatus | null>(null);
  const [minutes, setMinutes] = useState<number | null>(60);
  const [keepDisplayOn, setKeepDisplayOn] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const remaining = useSecondsUntil(status?.endsAtMs);

  useEffect(() => {
    awakeStatus().then(setStatus);
  }, []);
  useTauriEvent<AwakeStatus>(AWAKE_CHANGED_EVENT, setStatus);

  async function toggle() {
    try {
      setStatus(status?.active ? await stopAwake() : await startAwake(minutes, keepDisplayOn));
      setError(null);
    } catch (reason) {
      setError(String(reason));
    }
  }

  const active = status?.active ?? false;
  const state = !active
    ? "Đang tắt"
    : `Đang bật${status?.keepDisplayOn ? ", màn hình luôn sáng" : ""} · ${remaining === null ? "không giới hạn" : `còn ${countdown(remaining)}`}`;

  return (
    <section className={`utility-card ${active ? "on" : ""}`}>
      <header className="utility-header">
        <Coffee size={18} />
        <div>
          <h3>Giữ máy thức</h3>
          <p>Không cho máy ngủ khi build, tải file hay chạy job dài. Đang bật thì có ☕ trên thanh menu.</p>
        </div>
      </header>
      <div className="utility-status">{state}</div>
      <div className="utility-controls">
        {!active && <Segmented options={DURATIONS} value={minutes} onChange={setMinutes} />}
        <button className={active ? "secondary-button small" : "primary-button small"} onClick={toggle}>
          {active ? "Tắt" : "Bật"}
        </button>
      </div>
      {!active && (
        <label className="checkbox utility-option">
          <input type="checkbox" checked={keepDisplayOn} onChange={(event) => setKeepDisplayOn(event.target.checked)} />
          Giữ màn hình luôn sáng
        </label>
      )}
      {error && <p className="error-text utility-error">{error}</p>}
    </section>
  );
}
