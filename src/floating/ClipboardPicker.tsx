import { useCallback, useEffect, useRef, useState, type KeyboardEvent } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Pin, ShieldCheck, X } from "lucide-react";
import { timeAgo } from "../lib/format";
import { useTauriEvent } from "../lib/useTauriEvent";
import { ClearHistoryButton } from "../modules/clipboard/ClearHistoryButton";
import {
  CLIPBOARD_CHANGED_EVENT,
  PICKER_SHOWN_EVENT,
  canPaste,
  clipboardHistory,
  deleteClip,
  describeClip,
  imageSrc,
  matchesClip,
  pasteClip,
  pinnedFirst,
  requestPastePermission,
  type ClipItem,
} from "../modules/clipboard/api";

const QUICK_PICK_COUNT = 9;

function firstLine(text: string): string {
  return text.trim().split("\n")[0];
}

export function ClipboardPicker() {
  const [items, setItems] = useState<ClipItem[]>([]);
  const [query, setQuery] = useState("");
  const [selected, setSelected] = useState(0);
  const [pasteAllowed, setPasteAllowed] = useState(true);
  const inputRef = useRef<HTMLInputElement>(null);
  const listRef = useRef<HTMLUListElement>(null);

  const refresh = useCallback(() => {
    clipboardHistory().then((history) => setItems(pinnedFirst(history)));
    canPaste().then(setPasteAllowed);
  }, []);

  const resetForNewSession = useCallback(() => {
    setQuery("");
    setSelected(0);
    refresh();
    inputRef.current?.focus();
  }, [refresh]);

  useEffect(refresh, [refresh]);
  useTauriEvent(CLIPBOARD_CHANGED_EVENT, refresh);
  useTauriEvent(PICKER_SHOWN_EVENT, resetForNewSession);

  const visible = items.filter((item) => matchesClip(item, query));
  const current = visible[selected];

  useEffect(() => setSelected(0), [query]);
  useEffect(() => {
    setSelected((index) => Math.max(Math.min(index, visible.length - 1), 0));
  }, [visible.length]);
  useEffect(() => {
    listRef.current?.children[selected]?.scrollIntoView({ block: "nearest" });
  }, [selected]);

  function choose(item: ClipItem | undefined, plainText: boolean) {
    if (item) pasteClip(item.id, plainText);
  }

  function onKeyDown(event: KeyboardEvent) {
    if (event.key === "Escape") {
      event.preventDefault();
      invoke("floating_dismiss", { label: "picker" });
    } else if (event.key === "ArrowDown") {
      event.preventDefault();
      setSelected((index) => Math.min(index + 1, visible.length - 1));
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      setSelected((index) => Math.max(index - 1, 0));
    } else if (event.key === "Enter") {
      event.preventDefault();
      choose(current, event.altKey);
    } else if (event.metaKey && /^Digit[1-9]$/.test(event.code)) {
      event.preventDefault();
      choose(visible[Number(event.code.slice(5)) - 1], event.altKey);
    }
  }

  return (
    <div className="shell picker" onKeyDown={onKeyDown}>
      <div className="picker-toolbar">
        <input
          ref={inputRef}
          autoFocus
          className="picker-search"
          placeholder="Gõ để tìm…"
          value={query}
          onChange={(event) => setQuery(event.target.value)}
        />
        <ClearHistoryButton items={items} />
      </div>

      <ul className="picker-list" ref={listRef}>
        {visible.map((item, index) => (
          <li
            key={item.id}
            className={`picker-row ${index === selected ? "selected" : ""}`}
            onMouseMove={() => setSelected(index)}
            onClick={(event) => choose(item, event.altKey)}
          >
            {item.pinned && <Pin size={11} className="pinned-icon" />}
            {item.image && <img className="picker-thumb" src={imageSrc(item.image)} alt="" loading="lazy" />}
            <span className="picker-text">{item.image ? describeClip(item) : firstLine(item.text)}</span>
            <span className="picker-hint">
              {index < QUICK_PICK_COUNT ? `⌘${index + 1}` : timeAgo(item.copiedAt)}
            </span>
            <button
              className="picker-delete"
              title="Xoá mục này"
              aria-label="Xoá mục này"
              onMouseDown={(event) => event.preventDefault()}
              onClick={(event) => {
                event.stopPropagation();
                deleteClip(item.id);
              }}
            >
              <X size={13} />
            </button>
          </li>
        ))}
        {visible.length === 0 && <li className="empty">{query ? "Không có mục nào khớp" : "Chưa có gì trong lịch sử"}</li>}
      </ul>

      {current && <PickerPreview item={current} />}

      <footer className="statusbar">
        {pasteAllowed ? (
          <span>↵ dán · ⌥↵ không định dạng · ⌘1–9 · Esc</span>
        ) : (
          <>
            <span>↵ copy (chưa tự dán được)</span>
            <button className="link-button" onClick={() => requestPastePermission()}>
              <ShieldCheck size={12} /> Bật tự dán
            </button>
          </>
        )}
      </footer>
    </div>
  );
}

function PickerPreview({ item }: { item: ClipItem }) {
  const details = [item.sourceApp, timeAgo(item.copiedAt), item.hasFormatting ? "có định dạng" : null]
    .filter(Boolean)
    .join(" · ");
  return (
    <div className="picker-preview">
      {item.image ? (
        <img src={imageSrc(item.image)} alt="" />
      ) : (
        <pre>{item.text.length > 600 ? `${item.text.slice(0, 600)}…` : item.text}</pre>
      )}
      <div className="picker-preview-meta">{details}</div>
    </div>
  );
}
