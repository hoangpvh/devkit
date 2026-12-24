import { useEffect, useState, type FormEvent, type KeyboardEvent } from "react";
import { saveEmail, savedEmail } from "./api";

export function QuotaFooter({ onEmailChanged }: { onEmailChanged: () => void }) {
  const [email, setEmail] = useState<string | null>(null);
  const [editing, setEditing] = useState(false);

  useEffect(() => {
    savedEmail().then(setEmail);
  }, []);

  function onSaved(saved: string | null) {
    setEmail(saved);
    setEditing(false);
    onEmailChanged();
  }

  if (editing) return <EmailForm email={email} onSaved={onSaved} onCancel={() => setEditing(false)} />;

  return (
    <footer className="statusbar">
      <span>Bôi đen chữ → bấm icon, hoặc ⌃⌥T</span>
      <span>
        {email ? "~50.000 ký tự/ngày" : "~5.000 ký tự/ngày"} ·{" "}
        <button className="link-button" title={email ?? undefined} onClick={() => setEditing(true)}>
          {email ? "Đổi email" : "Thêm email"}
        </button>
      </span>
    </footer>
  );
}

interface EmailFormProps {
  email: string | null;
  onSaved: (email: string | null) => void;
  onCancel: () => void;
}

function EmailForm({ email, onSaved, onCancel }: EmailFormProps) {
  const [draft, setDraft] = useState(email ?? "");
  const [error, setError] = useState<string | null>(null);

  async function submit(event: FormEvent) {
    event.preventDefault();
    try {
      onSaved(await saveEmail(draft));
    } catch (reason) {
      setError(String(reason));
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
          aria-label="Email gửi cho MyMemory"
          value={draft}
          onChange={(event) => setDraft(event.target.value)}
        />
        <button type="submit" className="primary-button small">
          Lưu
        </button>
        <button type="button" className="link-button" onClick={onCancel}>
          Huỷ
        </button>
      </div>
      <span className={error ? "error-text" : undefined}>
        {error ?? "Email được gửi tới MyMemory mỗi lần dịch. Để trống để gỡ."}
      </span>
    </form>
  );
}
