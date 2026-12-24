import { useCallback, useEffect, useState, type KeyboardEvent } from "react";
import { EyeOff, Pin, PinOff, Search, X } from "lucide-react";
import { timeAgo } from "../../lib/format";
import { useTauriEvent } from "../../lib/useTauriEvent";
import { useTransientFlag } from "../../lib/useTransientFlag";
import {
  CLIPBOARD_CHANGED_EVENT,
  clipboardHistory,
  copyClip,
  deleteClip,
  imageSrc,
  matchesClip,
  pasteClip,
  pinnedFirst,
  togglePin,
  type ClipItem,
} from "./api";
import { ClearHistoryButton } from "./ClearHistoryButton";
import { IgnoredApps } from "./IgnoredApps";

const FEEDBACK_MS = 1200;

function useClipboardHistory() {
  const [items, setItems] = useState<ClipItem[]>([]);
  const refresh = useCallback(() => {
    clipboardHistory().then(setItems);
  }, []);

  useEffect(refresh, [refresh]);
  useTauriEvent(CLIPBOARD_CHANGED_EVENT, refresh);
  return items;
}

function ClipMeta({ item }: { item: ClipItem }) {
  const parts = [timeAgo(item.copiedAt)];
  if (item.sourceApp) parts.push(item.sourceApp);
  if (item.image) parts.push(`${item.image.width}×${item.image.height}`);
  else parts.push(`${item.text.length.toLocaleString("vi")} ký tự`);
  if (item.hasFormatting) parts.push("có định dạng");
  return <span>{parts.join(" · ")}</span>;
}

export function ClipboardView() {
  const items = useClipboardHistory();
  const [query, setQuery] = useState("");
  const [selected, setSelected] = useState(0);
  const [showIgnored, setShowIgnored] = useState(false);
  const [copiedId, setCopiedId] = useState<number | null>(null);
  const [showCopied, flashCopied] = useTransientFlag(FEEDBACK_MS);

  const visible = pinnedFirst(items).filter((item) => matchesClip(item, query));

  useEffect(() => setSelected(0), [query]);

  async function copy(item: ClipItem) {
    await copyClip(item.id);
    setCopiedId(item.id);
    flashCopied();
  }

  function onKeyDown(event: KeyboardEvent) {
    if (event.key === "ArrowDown") {
      event.preventDefault();
      setSelected((index) => Math.min(index + 1, visible.length - 1));
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      setSelected((index) => Math.max(index - 1, 0));
    } else if (event.key === "Enter" && visible[selected]) {
      pasteClip(visible[selected].id, event.altKey);
    }
  }

  return (
    <div className="module" onKeyDown={onKeyDown}>
      <div className="toolbar">
        <div className="search">
          <Search size={13} />
          <input
            autoFocus
            placeholder="Tìm chữ, tên app, “ảnh”…"
            value={query}
            onChange={(event) => setQuery(event.target.value)}
          />
        </div>
        <button
          className={`icon-button ${showIgnored ? "active" : ""}`}
          title="App bỏ qua"
          onClick={() => setShowIgnored(!showIgnored)}
        >
          <EyeOff size={14} />
        </button>
        <ClearHistoryButton items={items} />
      </div>

      {showIgnored && <IgnoredApps />}

      <ul className="clip-list">
        {visible.map((item, index) => (
          <li
            key={item.id}
            className={`clip-row ${index === selected ? "selected" : ""}`}
            onMouseEnter={() => setSelected(index)}
            onClick={() => copy(item)}
          >
            {item.image ? (
              <img className="clip-image" src={imageSrc(item.image)} alt="" loading="lazy" />
            ) : (
              <div className="clip-text">{item.text}</div>
            )}
            <div className="clip-meta">
              {item.pinned && <Pin size={11} className="pinned-icon" />}
              {showCopied && copiedId === item.id ? <span className="copied">Đã copy ✓</span> : <ClipMeta item={item} />}
              <div className="clip-actions" onClick={(event) => event.stopPropagation()}>
                <button className="icon-button" title={item.pinned ? "Bỏ ghim" : "Ghim"} onClick={() => togglePin(item.id)}>
                  {item.pinned ? <PinOff size={13} /> : <Pin size={13} />}
                </button>
                <button className="icon-button danger" title="Xoá" onClick={() => deleteClip(item.id)}>
                  <X size={14} />
                </button>
              </div>
            </div>
          </li>
        ))}
        {visible.length === 0 && (
          <li className="empty">{query ? "Không có mục nào khớp" : "Copy gì đó, nó sẽ hiện ở đây"}</li>
        )}
      </ul>

      <footer className="statusbar">
        <span>{items.length} mục</span>
        <span>Click copy · ↵ dán · ⌥↵ dán không định dạng</span>
      </footer>
    </div>
  );
}
