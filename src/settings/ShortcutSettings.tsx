import { useEffect, useState, type KeyboardEvent } from "react";
import { TriangleAlert } from "lucide-react";
import {
  acceleratorFromEvent,
  formatAccelerator,
  listShortcuts,
  resetShortcuts,
  setShortcut,
  suspendShortcuts,
  type Binding,
  type ShortcutAction,
} from "../lib/shortcuts";

const ACTION_LABELS: Record<ShortcutAction, { label: string; hint: string }> = {
  togglePopover: { label: "Mở / ẩn DevKit", hint: "Dùng được ở bất kỳ đâu" },
  clipboardPicker: { label: "Bảng Clipboard tại con trỏ", hint: "↵ dán · ⌥↵ dán không định dạng · ⌘1–9" },
  translateClipboard: { label: "Dịch đoạn đang bôi đen", hint: "Bôi đen chữ rồi bấm, bản dịch hiện cạnh con trỏ" },
};

export function ShortcutSettings() {
  const [bindings, setBindings] = useState<Binding[]>([]);
  const [recording, setRecording] = useState<ShortcutAction | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    listShortcuts().then(setBindings);
  }, []);

  useEffect(() => {
    if (!recording) return;
    suspendShortcuts(true);
    return () => {
      suspendShortcuts(false);
    };
  }, [recording]);

  async function onRecordKey(event: KeyboardEvent, action: ShortcutAction) {
    event.preventDefault();
    event.stopPropagation();
    if (event.key === "Escape") {
      setRecording(null);
      return;
    }
    const accelerator = acceleratorFromEvent(event);
    if (!accelerator) return;
    setRecording(null);
    try {
      setBindings(await setShortcut(action, accelerator));
      setError(null);
    } catch (reason) {
      setError(String(reason));
    }
  }

  return (
    <section>
      <h2>
        Phím tắt
        <button className="link-button reset-link" onClick={async () => setBindings(await resetShortcuts())}>
          Mặc định
        </button>
      </h2>
      {bindings.map((binding) => {
        const { label, hint } = ACTION_LABELS[binding.action];
        const isRecording = recording === binding.action;
        return (
          <div key={binding.action} className="setting-row">
            <div>
              <div className="setting-label">{label}</div>
              <div className="setting-hint">{hint}</div>
            </div>
            <button
              className={`shortcut-recorder ${isRecording ? "recording" : ""}`}
              onClick={() => setRecording(isRecording ? null : binding.action)}
              onKeyDown={(event) => isRecording && onRecordKey(event, binding.action)}
              onBlur={() => isRecording && setRecording(null)}
              title={binding.registered ? "Bấm để đổi" : "Phím này đang bị app khác chiếm, bấm để đổi"}
            >
              {isRecording ? "Nhấn tổ hợp phím…" : formatAccelerator(binding.accelerator)}
              {!binding.registered && !isRecording && <TriangleAlert size={12} className="warn-icon" />}
            </button>
          </div>
        );
      })}
      {error && <div className="banner error inline">{error}</div>}
    </section>
  );
}
