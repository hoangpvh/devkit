import { useEffect, useState, type FormEvent, type KeyboardEvent } from "react";
import { ShieldCheck } from "lucide-react";
import { ErrorText } from "../../components/ErrorText";
import { requestAccessibility, useAccessibilityGranted } from "../../lib/accessibility";
import { toAppError, type AppError } from "../../lib/errors";
import { usePreferences, useTranslator } from "../../lib/preferences";
import { formatAccelerator, useShortcut } from "../../lib/shortcuts";
import { saveEmail, savedEmail } from "./api";

export function QuotaFooter({ onEmailChanged }: { onEmailChanged: () => void }) {
  const t = useTranslator();
  const [email, setEmail] = useState<string | null>(null);
  const [editing, setEditing] = useState(false);

  useEffect(() => {
    void savedEmail().then(setEmail);
  }, []);

  function onSaved(saved: string | null) {
    setEmail(saved);
    setEditing(false);
    onEmailChanged();
  }

  if (editing) return <EmailForm email={email} onSaved={onSaved} onCancel={() => setEditing(false)} />;

  return (
    <footer className="statusbar">
      <SelectionHint />
      <span>
        {email ? t("translate.quotaEmail") : t("translate.quotaFree")} ·{" "}
        <button className="link-button" title={email ?? undefined} onClick={() => setEditing(true)}>
          {email ? t("translate.changeEmail") : t("translate.addEmail")}
        </button>
      </span>
    </footer>
  );
}

function SelectionHint() {
  const { preferences, t } = usePreferences();
  const granted = useAccessibilityGranted();
  const binding = useShortcut("translateClipboard");

  if (granted === false) {
    return (
      <button className="link-button" onClick={requestAccessibility}>
        <ShieldCheck size={12} /> {t("translate.enableAnywhere")}
      </button>
    );
  }
  const shortcut = binding?.registered ? formatAccelerator(binding.accelerator) : null;
  if (preferences.selectionBubble) {
    return <span>{shortcut ? t("translate.hint", { shortcut }) : t("translate.hintIcon")}</span>;
  }
  return <span>{shortcut && t("translate.hintShortcut", { shortcut })}</span>;
}

interface EmailFormProps {
  email: string | null;
  onSaved: (email: string | null) => void;
  onCancel: () => void;
}

function EmailForm({ email, onSaved, onCancel }: EmailFormProps) {
  const t = useTranslator();
  const [draft, setDraft] = useState(email ?? "");
  const [error, setError] = useState<AppError | null>(null);

  async function submit(event: FormEvent) {
    event.preventDefault();
    try {
      onSaved(await saveEmail(draft));
    } catch (reason) {
      setError(toAppError(reason));
    }
  }

  function cancelOnEscape(event: KeyboardEvent) {
    if (event.key !== "Escape") return;
    event.stopPropagation();
    onCancel();
  }

  return (
    <form className="statusbar email-form" onSubmit={submit} onKeyDown={cancelOnEscape}>
      <div className="email-form-row">
        <input
          autoFocus
          type="text"
          inputMode="email"
          autoCapitalize="off"
          autoCorrect="off"
          spellCheck={false}
          placeholder="email@example.com"
          aria-label={t("translate.emailLabel")}
          value={draft}
          onChange={(event) => setDraft(event.target.value)}
        />
        <button type="submit" className="primary-button small">
          {t("common.save")}
        </button>
        <button type="button" className="link-button" onClick={onCancel}>
          {t("common.cancel")}
        </button>
      </div>
      {error ? <ErrorText error={error} /> : <span>{t("translate.emailHint")}</span>}
    </form>
  );
}
