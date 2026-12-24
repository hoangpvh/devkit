import { Trash2 } from "lucide-react";
import { useTransientFlag } from "../../lib/useTransientFlag";
import { clearClips, type ClipItem } from "./api";

const CONFIRM_MS = 3000;

export function ClearHistoryButton({ items }: { items: ClipItem[] }) {
  const [confirming, askConfirm] = useTransientFlag(CONFIRM_MS);
  const removable = items.filter((item) => !item.pinned).length;

  if (removable === 0) return null;

  return (
    <button
      className={`pill-button clear-history ${confirming ? "danger" : ""}`}
      title="Xoá toàn bộ lịch sử, giữ lại mục đã ghim"
      onMouseDown={(event) => event.preventDefault()}
      onClick={() => (confirming ? clearClips() : askConfirm())}
    >
      <Trash2 size={12} /> {confirming ? `Xoá ${removable} mục?` : "Xoá hết"}
    </button>
  );
}
