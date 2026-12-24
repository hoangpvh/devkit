import { invoke } from "@tauri-apps/api/core";

export function SelectionBubble() {
  return (
    <button className="selection-bubble" title="Dịch đoạn đang bôi đen (bấm hoặc chạm Shift)" onClick={() => invoke("bubble_activate")}>
      <img src="/devkit-icon.png" alt="DevKit" draggable={false} />
    </button>
  );
}
