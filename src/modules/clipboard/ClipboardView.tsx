import { useRef, useState, type KeyboardEvent } from "react";
import { EyeOff, Pin, PinOff, Search, ShieldCheck, X } from "lucide-react";
import { ErrorBanner } from "../../components/ErrorText";
import { PermissionPrompt } from "../../components/PermissionPrompt";
import { requestAccessibility, useAccessibilityGranted } from "../../lib/accessibility";
import { timeAgo } from "../../lib/format";
import { useTranslator } from "../../lib/preferences";
import { useTransientError } from "../../lib/useTransientError";
import { useTransientFlag } from "../../lib/useTransientFlag";
import {
  clearClips,
  copyClip,
  deleteClip,
  describeClip,
  imageSrc,
  matchesClip,
  pasteClip,
  togglePin,
  type ClipItem,
} from "./api";
import { ClearHistoryButton } from "./ClearHistoryButton";
import { IgnoredApps } from "./IgnoredApps";
import { useClipboardHistory } from "./useClipboardHistory";

const FEEDBACK_MS = 1200;

function ClipMeta({ item }: { item: ClipItem }) {
  const t = useTranslator();
  const parts = [timeAgo(t, item.copiedAt)];
  if (item.sourceApp) parts.push(item.sourceApp);
  if (item.image) parts.push(`${item.image.width}×${item.image.height}`);
  else parts.push(t.plural("clipboard.chars", item.text.length));
  if (item.hasFormatting) parts.push(t("clipboard.formatted"));
  return <span>{parts.join(" · ")}</span>;
}

export function ClipboardView() {
  const t = useTranslator();
  const { items: loaded, saveError } = useClipboardHistory();
  const items = loaded ?? [];
  const granted = useAccessibilityGranted();
  const [query, setQuery] = useState("");
  const [highlighted, setHighlighted] = useState(0);
  const listRef = useRef<HTMLUListElement>(null);
  const [showIgnored, setShowIgnored] = useState(false);
  const [askPermission, setAskPermission] = useState(false);
  const [copiedId, setCopiedId] = useState<number | null>(null);
  const [showCopied, flashCopied] = useTransientFlag(FEEDBACK_MS);
  const { error: actionError, attempt } = useTransientError();

  const visible = items.filter((item) => matchesClip(t, item, query));
  const selected = Math.max(Math.min(highlighted, visible.length - 1), 0);

  async function copy(item: ClipItem) {
    if (!(await attempt(copyClip(item.id)))) return;
    setCopiedId(item.id);
    flashCopied();
  }

  function highlight(index: number) {
    setHighlighted(index);
    listRef.current?.children[index]?.scrollIntoView({ block: "nearest" });
  }

  async function paste(item: ClipItem, plainText: boolean) {
    if (granted === false) {
      setAskPermission(true);
      await copy(item);
      return;
    }
    await attempt(pasteClip(item.id, plainText));
  }

  function onKeyDown(event: KeyboardEvent) {
    if (event.key === "ArrowDown") {
      event.preventDefault();
      highlight(Math.max(0, Math.min(selected + 1, visible.length - 1)));
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      highlight(Math.max(selected - 1, 0));
    } else if (event.key === "Enter" && event.target instanceof HTMLInputElement && visible[selected]) {
      void paste(visible[selected], event.altKey);
    }
  }

  return (
    <div className="module" onKeyDown={onKeyDown}>
      <div className="toolbar">
        <div className="search">
          <Search size={13} />
          <input
            autoFocus
            placeholder={t("clipboard.search")}
            value={query}
            onChange={(event) => {
              setQuery(event.target.value);
              setHighlighted(0);
            }}
          />
        </div>
        <button
          className={`icon-button ${showIgnored ? "active" : ""}`}
          title={t("clipboard.ignoredApps")}
          aria-pressed={showIgnored}
          onClick={() => setShowIgnored(!showIgnored)}
        >
          <EyeOff size={14} />
        </button>
        <ClearHistoryButton items={items} onClear={() => attempt(clearClips())} />
      </div>

      {showIgnored && <IgnoredApps />}
      {askPermission && granted === false && <PermissionPrompt />}

      <ul className="clip-list" ref={listRef}>
        {visible.map((item, index) => (
          <li
            key={item.id}
            className={`clip-row ${index === selected ? "selected" : ""}`}
            onMouseMove={() => setHighlighted(index)}
            onClick={() => copy(item)}
          >
            {item.image ? (
              <img className="clip-image" src={imageSrc(item.image)} alt={describeClip(t, item)} loading="lazy" />
            ) : (
              <div className="clip-text">{item.text}</div>
            )}
            <div className="clip-meta">
              {item.pinned && <Pin size={11} className="pinned-icon" />}
              {showCopied && copiedId === item.id ? (
                <span className="copied">{t("common.copied")}</span>
              ) : (
                <ClipMeta item={item} />
              )}
              <div className="clip-actions" onClick={(event) => event.stopPropagation()}>
                <button
                  className="icon-button"
                  title={item.pinned ? t("clipboard.unpin") : t("clipboard.pin")}
                  onClick={() => attempt(togglePin(item.id))}
                >
                  {item.pinned ? <PinOff size={13} /> : <Pin size={13} />}
                </button>
                <button
                  className="icon-button danger"
                  title={t("clipboard.delete")}
                  onClick={() => attempt(deleteClip(item.id))}
                >
                  <X size={14} />
                </button>
              </div>
            </div>
          </li>
        ))}
        {loaded && visible.length === 0 && (
          <li className="empty">{query.trim() ? t("clipboard.noMatch") : t("clipboard.empty")}</li>
        )}
      </ul>

      <ErrorBanner error={actionError ?? saveError} />

      <footer className="statusbar">
        <span>{t.plural("clipboard.items", items.length)}</span>
        {granted === false ? (
          <span className="paste-off">
            {t("clipboard.copyOnly")}
            <button className="link-button" onClick={requestAccessibility}>
              <ShieldCheck size={12} /> {t("clipboard.enablePaste")}
            </button>
          </span>
        ) : (
          <span>{t("clipboard.hint")}</span>
        )}
      </footer>
    </div>
  );
}
