import { invoke } from "@tauri-apps/api/core";
import { useTranslator } from "../lib/preferences";

export function SelectionBubble() {
  const t = useTranslator();
  return (
    <button className="selection-bubble" title={t("translate.bubble")} onClick={() => void invoke("bubble_activate")}>
      <img src="/devkit-icon.png" alt="DevKit" draggable={false} />
    </button>
  );
}
