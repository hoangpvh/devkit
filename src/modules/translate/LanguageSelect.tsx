import { useTranslator } from "../../lib/preferences";
import { AUTO, TARGET_LANGUAGES } from "./languages";

export function LanguageSelect({ value, onChange }: { value: string; onChange: (value: string) => void }) {
  const t = useTranslator();
  return (
    <select
      className="language-select"
      aria-label={t("translate.target")}
      value={value}
      onChange={(event) => onChange(event.target.value)}
    >
      <option value={AUTO}>{t("translate.auto")}</option>
      {Object.entries(TARGET_LANGUAGES).map(([code, label]) => (
        <option key={code} value={code}>
          {label}
        </option>
      ))}
    </select>
  );
}
