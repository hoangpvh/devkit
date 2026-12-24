import { usePreferences, type LanguageChoice } from "../lib/preferences";

export function LanguagePicker() {
  const { preferences, t, update } = usePreferences();
  return (
    <select
      className="language-select"
      aria-label={t("settings.language")}
      value={preferences.language}
      onChange={(event) => update({ language: event.target.value as LanguageChoice })}
    >
      <option value="system">{t("settings.languageSystem")}</option>
      <option value="en">English</option>
      <option value="vi">Tiếng Việt</option>
    </select>
  );
}
