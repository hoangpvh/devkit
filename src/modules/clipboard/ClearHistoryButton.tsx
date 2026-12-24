import { Trash2 } from "lucide-react";
import { useTranslator } from "../../lib/preferences";
import { useTransientFlag } from "../../lib/useTransientFlag";
import { clearClips, type ClipItem } from "./api";

const CONFIRM_MS = 3000;

export function ClearHistoryButton({ items }: { items: ClipItem[] }) {
  const t = useTranslator();
  const [confirming, askConfirm] = useTransientFlag(CONFIRM_MS);
  const removable = items.filter((item) => !item.pinned).length;

  if (removable === 0) return null;

  return (
    <button
      className={`pill-button clear-history ${confirming ? "danger" : ""}`}
      title={t("clipboard.clearHint")}
      onMouseDown={(event) => event.preventDefault()}
      onClick={() => (confirming ? clearClips() : askConfirm())}
    >
      <Trash2 size={12} /> {confirming ? t.plural("clipboard.clearConfirm", removable) : t("clipboard.clear")}
    </button>
  );
}
