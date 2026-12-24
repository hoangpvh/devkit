import { useState, type KeyboardEvent } from "react";
import { EyeOff, Pin, PinOff, Search, X } from "lucide-react";
import { ErrorBanner } from "../../components/ErrorText";
import { PermissionPrompt } from "../../components/PermissionPrompt";
import { useAccessibilityGranted } from "../../lib/accessibility";
import { toAppError } from "../../lib/errors";
import { timeAgo } from "../../lib/format";
import { useTranslator } from "../../lib/preferences";
import { useTransientError } from "../../lib/useTransientError";
import { useTransientFlag } from "../../lib/useTransientFlag";
import { copyClip, deleteClip, imageSrc, matchesClip, pasteClip, togglePin, type ClipItem } from "./api";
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
  const { items, saveError } = useClipboardHistory();
  const granted = useAccessibilityGranted();
  const [query, setQuery] = useState("");
  const [selected, setSelected] = useState(0);
  const [showIgnored, setShowIgnored] = useState(false);
  const [askPermission, setAskPermission] = useState(false);
  const [copiedId, setCopiedId] = useState<number | null>(null);
  const [showCopied, flashCopied] = useTransientFlag(FEEDBACK_MS);
  const [actionError, setActionError] = useTransientError();

  const visible = items.filter((item) => matchesClip(t, item, query));

  async function copy(item: ClipItem) {
    try {
      await copyClip(item.id);
      setCopiedId(item.id);
      flashCopied();
    } catch (reason) {
      setActionError(toAppError(reason));
    }
  }

  async function paste(item: ClipItem, plainText: boolean) {
    if (granted === false) {
      setAskPermission(true);
      await copy(item);
      return;
    }
    pasteClip(item.id, plainText).catch((reason) => setActionError(toAppError(reason)));
  }

  function onKeyDown(event: KeyboardEvent) {
    if (event.key === "ArrowDown") {
      event.preventDefault();
      setSelected((index) => Math.max(0, Math.min(index + 1, visible.length - 1)));
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      setSelected((index) => Math.max(index - 1, 0));
    } else if (event.key === "Enter" && event.target instanceof HTMLInputElement && visible[selected]) {
      paste(visible[selected], event.altKey);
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
              setSelected(0);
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
        <ClearHistoryButton items={items} />
      </div>

      {showIgnored && <IgnoredApps />}
      {askPermission && granted === false && <PermissionPrompt />}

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
              {showCopied && copiedId === item.id ? (
                <span className="copied">{t("common.copied")}</span>
              ) : (
                <ClipMeta item={item} />
              )}
              <div className="clip-actions" onClick={(event) => event.stopPropagation()}>
                <button
                  className="icon-button"
                  title={item.pinned ? t("clipboard.unpin") : t("clipboard.pin")}
                  onClick={() => togglePin(item.id)}
                >
                  {item.pinned ? <PinOff size={13} /> : <Pin size={13} />}
                </button>
                <button
                  className="icon-button danger"
                  title={t("clipboard.delete")}
                  onClick={() => deleteClip(item.id)}
                >
                  <X size={14} />
                </button>
              </div>
            </div>
          </li>
        ))}
        {visible.length === 0 && (
          <li className="empty">{query ? t("clipboard.noMatch") : t("clipboard.empty")}</li>
        )}
      </ul>

      <ErrorBanner error={actionError ?? saveError} />

      <footer className="statusbar">
        <span>{t.plural("clipboard.items", items.length)}</span>
        <span>{t("clipboard.hint")}</span>
      </footer>
    </div>
  );
}
