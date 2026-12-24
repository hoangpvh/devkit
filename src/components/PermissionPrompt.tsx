import { ShieldCheck } from "lucide-react";
import { openAccessibilitySettings, requestAccessibility } from "../lib/accessibility";
import { useTranslator } from "../lib/preferences";

export function PermissionButtons() {
  const t = useTranslator();
  return (
    <div className="permission-buttons">
      <button className="primary-button small" onClick={() => requestAccessibility()}>
        <ShieldCheck size={14} /> {t("permission.allow")}
      </button>
      <button className="link-button" onClick={() => openAccessibilitySettings()}>
        {t("permission.openSettings")}
      </button>
    </div>
  );
}

export function PermissionPrompt() {
  const t = useTranslator();
  return (
    <div className="permission-prompt">
      <p>{t("permission.why")}</p>
      <PermissionButtons />
    </div>
  );
}
