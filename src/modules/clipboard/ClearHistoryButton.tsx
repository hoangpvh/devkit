import { Trash2 } from "lucide-react";
import { useTranslator } from "../../lib/preferences";
import { useTransientFlag } from "../../lib/useTransientFlag";
import type { ClipItem } from "./api";

const CONFIRM_MS = 3000;

export function ClearHistoryButton({ items, onClear }: { items: ClipItem[]; onClear: () => void }) {
  const t = useTranslator();
  const [confirming, askConfirm] = useTransientFlag(CONFIRM_MS);
  const removable = items.filter((item) => !item.pinned).length;

  if (removable === 0) return null;

  return (
    <button
      className={`pill-button clear-history ${confirming ? "danger" : ""}`}
      title={t("clipboard.clearHint")}
      onMouseDown={(event) => event.preventDefault()}
      onClick={() => (confirming ? onClear() : askConfirm())}
    >
      <Trash2 size={12} /> {confirming ? t.plural("clipboard.clearConfirm", removable) : t("clipboard.clear")}
    </button>
  );
}
