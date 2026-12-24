import { useState } from "react";
import { Keyboard, Lock } from "lucide-react";
import { lockKeyboard } from "./api";
import { Segmented } from "./Segmented";

const DURATIONS = [
  { value: 60, label: "1 phút" },
  { value: 120, label: "2 phút" },
  { value: 300, label: "5 phút" },
];

export function KeyboardLockCard() {
  const [seconds, setSeconds] = useState(120);
  const [error, setError] = useState<string | null>(null);

  async function lock() {
    try {
      await lockKeyboard(seconds);
      setError(null);
    } catch (reason) {
      setError(String(reason));
    }
  }

  return (
    <section className="utility-card">
      <header className="utility-header">
        <Keyboard size={18} />
        <div>
          <h3>Khoá bàn phím</h3>
          <p>Chặn mọi phím, kể cả phím âm lượng và độ sáng, để lau bàn phím. Giữ nút trên màn hình để mở khoá.</p>
        </div>
      </header>
      <div className="utility-controls">
        <span className="muted">Tự mở sau</span>
        <Segmented options={DURATIONS} value={seconds} onChange={setSeconds} />
        <button className="primary-button small" onClick={lock}>
          <Lock size={13} /> Khoá
        </button>
      </div>
      {error && <p className="error-text utility-error">{error}</p>}
    </section>
  );
}
