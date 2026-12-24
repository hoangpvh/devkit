import { useEffect, useRef, useState, type KeyboardEvent } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Pin, ShieldCheck, X } from "lucide-react";
import { requestAccessibility, useAccessibilityGranted } from "../lib/accessibility";
import { ErrorBanner } from "../components/ErrorText";
import { timeAgo } from "../lib/format";
import { isWindows } from "../lib/platform";
import { useTranslator } from "../lib/preferences";
import { hasCommandKey } from "../lib/shortcuts";
import { useTauriEvent } from "../lib/useTauriEvent";
import { useTransientError } from "../lib/useTransientError";
import { ClearHistoryButton } from "../modules/clipboard/ClearHistoryButton";
import {
  PICKER_SHOWN_EVENT,
  clearClips,
  deleteClip,
  describeClip,
  imageSrc,
  matchesClip,
  pasteClip,
  type ClipItem,
} from "../modules/clipboard/api";
import { useClipboardHistory } from "../modules/clipboard/useClipboardHistory";

const QUICK_PICK_COUNT = 9;
const PREVIEW_CHARS = 600;

const quickPickLabel = (number: number) => (isWindows() ? `Ctrl+${number}` : `⌘${number}`);

function firstLine(text: string): string {
  return text.trim().split("\n")[0];
}

export function ClipboardPicker() {
  const t = useTranslator();
  const { items: loaded, saveError, refresh } = useClipboardHistory();
  const items = loaded ?? [];
  const { error, attempt } = useTransientError();
  const pasteAllowed = useAccessibilityGranted();
  const [query, setQuery] = useState("");
  const [highlighted, setHighlighted] = useState(0);
  const inputRef = useRef<HTMLInputElement>(null);
  const listRef = useRef<HTMLUListElement>(null);

  useTauriEvent(PICKER_SHOWN_EVENT, () => {
    setQuery("");
    setHighlighted(0);
    refresh();
    inputRef.current?.focus();
  });

  const visible = items.filter((item) => matchesClip(t, item, query));
  const selected = Math.max(Math.min(highlighted, visible.length - 1), 0);
  const current = visible[selected];

  useEffect(() => {
    listRef.current?.children[selected]?.scrollIntoView({ block: "nearest" });
  }, [selected]);

  function choose(item: ClipItem | undefined, plainText: boolean) {
    if (item) void attempt(pasteClip(item.id, plainText));
  }

  function onKeyDown(event: KeyboardEvent) {
    if (event.key === "Escape") {
      event.preventDefault();
      void invoke("floating_dismiss", { label: "picker" });
    } else if (event.key === "ArrowDown") {
      event.preventDefault();
      setHighlighted(Math.min(selected + 1, visible.length - 1));
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      setHighlighted(Math.max(selected - 1, 0));
    } else if (event.key === "Enter") {
      event.preventDefault();
      choose(current, event.altKey);
    } else if (hasCommandKey(event) && /^Digit[1-9]$/.test(event.code)) {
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
          placeholder={t("clipboard.typeToFind")}
          value={query}
          onChange={(event) => {
            setQuery(event.target.value);
            setHighlighted(0);
          }}
        />
        <ClearHistoryButton items={items} onClear={() => attempt(clearClips())} />
      </div>

      <ul className="picker-list" ref={listRef}>
        {visible.map((item, index) => (
          <li
            key={item.id}
            className={`picker-row ${index === selected ? "selected" : ""}`}
            onMouseMove={() => setHighlighted(index)}
            onClick={(event) => choose(item, event.altKey)}
          >
            {item.pinned && <Pin size={11} className="pinned-icon" />}
            {item.image && <img className="picker-thumb" src={imageSrc(item.image)} alt="" loading="lazy" />}
            <span className="picker-text">{item.image ? describeClip(t, item) : firstLine(item.text)}</span>
            <span className="picker-hint">
              {index < QUICK_PICK_COUNT ? quickPickLabel(index + 1) : timeAgo(t, item.copiedAt)}
            </span>
            <button
              className="picker-delete"
              title={t("clipboard.delete")}
              onMouseDown={(event) => event.preventDefault()}
              onClick={(event) => {
                event.stopPropagation();
                void attempt(deleteClip(item.id));
              }}
            >
              <X size={13} />
            </button>
          </li>
        ))}
        {loaded && visible.length === 0 && (
          <li className="empty">{query.trim() ? t("clipboard.noMatch") : t("clipboard.empty")}</li>
        )}
      </ul>

      {current && <PickerPreview item={current} />}
      <ErrorBanner error={error ?? saveError} />

      <footer className="statusbar">
        {pasteAllowed === false ? (
          <>
            <span>{t("clipboard.copyOnly")}</span>
            <button className="link-button" onClick={requestAccessibility}>
              <ShieldCheck size={12} /> {t("clipboard.enablePaste")}
            </button>
          </>
        ) : (
          <span>{t("clipboard.pickerHint")}</span>
        )}
      </footer>
    </div>
  );
}

function PickerPreview({ item }: { item: ClipItem }) {
  const t = useTranslator();
  const details = [item.sourceApp, timeAgo(t, item.copiedAt), item.hasFormatting ? t("clipboard.formatted") : null]
    .filter(Boolean)
    .join(" · ");
  return (
    <div className="picker-preview">
      {item.image ? (
        <img src={imageSrc(item.image)} alt={describeClip(t, item)} />
      ) : (
        <pre>{item.text.length > PREVIEW_CHARS ? `${item.text.slice(0, PREVIEW_CHARS)}…` : item.text}</pre>
      )}
      <div className="picker-preview-meta">{details}</div>
    </div>
  );
}
