import type { ReactNode } from "react";

interface ToggleProps {
  label: string;
  hint: ReactNode;
  checked: boolean;
  icon?: ReactNode;
  onChange: (checked: boolean) => void;
}

export function Toggle({ label, hint, checked, icon, onChange }: ToggleProps) {
  return (
    <label className="setting-row clickable">
      <div className="setting-text">
        {icon && <span className="setting-icon">{icon}</span>}
        <div>
          <div className="setting-label">{label}</div>
          <div className="setting-hint">{hint}</div>
        </div>
      </div>
      <input
        type="checkbox"
        role="switch"
        className="switch"
        checked={checked}
        onChange={(event) => onChange(event.target.checked)}
      />
    </label>
  );
}
