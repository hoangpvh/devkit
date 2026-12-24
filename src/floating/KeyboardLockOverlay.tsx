import { useEffect, useRef, useState, type CSSProperties } from "react";
import { Lock } from "lucide-react";
import { countdown } from "../lib/format";
import { useSecondsUntil } from "../lib/useSecondsUntil";
import { useTauriEvent } from "../lib/useTauriEvent";
import { KEYLOCK_CHANGED_EVENT, keylockStatus, unlockKeyboard, type KeylockStatus } from "../modules/utilities/api";

const HOLD_TO_UNLOCK_MS = 1500;

export function KeyboardLockOverlay() {
  const [status, setStatus] = useState<KeylockStatus | null>(null);
  const remaining = useSecondsUntil(status?.unlocksAtMs);

  useEffect(() => {
    keylockStatus().then(setStatus);
  }, []);
  useTauriEvent<KeylockStatus>(KEYLOCK_CHANGED_EVENT, setStatus);

  return (
    <div className="shell keylock">
      <div className="drag-handle" data-tauri-drag-region />
      <div className="keylock-body" data-tauri-drag-region>
        <Lock size={30} />
        <h2>Bàn phím đang khoá</h2>
        <p className="muted">{remaining === null ? " " : `Tự mở sau ${countdown(remaining)}`}</p>
        <HoldToUnlock />
      </div>
    </div>
  );
}

function HoldToUnlock() {
  const [progress, setProgress] = useState(0);
  const frame = useRef<number | null>(null);

  function cancel() {
    if (frame.current !== null) cancelAnimationFrame(frame.current);
    frame.current = null;
    setProgress(0);
  }

  function start() {
    const startedAt = performance.now();
    const step = (now: number) => {
      const next = Math.min(1, (now - startedAt) / HOLD_TO_UNLOCK_MS);
      setProgress(next);
      if (next < 1) {
        frame.current = requestAnimationFrame(step);
      } else {
        frame.current = null;
        unlockKeyboard();
        setProgress(0);
      }
    };
    frame.current = requestAnimationFrame(step);
  }

  useEffect(() => cancel, []);

  return (
    <button
      className="hold-button"
      onPointerDown={start}
      onPointerUp={cancel}
      onPointerLeave={cancel}
      style={{ "--progress": progress } as CSSProperties}
    >
      <span>{progress > 0 ? "Giữ tiếp…" : "Giữ để mở khoá"}</span>
    </button>
  );
}
