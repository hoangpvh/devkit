import type { ModuleId } from "./preferences";

const STORAGE_KEY = "devkit.settings";
const MODULE_IDS: ModuleId[] = ["ports", "system", "clipboard", "translate", "utilities"];

/** 0.1 kept disabled modules in the web view, where the backend could not see them. */
export function takeLegacyDisabledModules(): ModuleId[] | null {
  try {
    const { disabledModules, ...rest } = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? "{}");
    if (!Array.isArray(disabledModules)) return null;
    localStorage.setItem(STORAGE_KEY, JSON.stringify(rest));
    const known = MODULE_IDS.filter((id) => disabledModules.includes(id));
    return known.length > 0 ? known : null;
  } catch {
    return null;
  }
}
