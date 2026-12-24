import { convertFileSrc, invoke } from "@tauri-apps/api/core";

export interface ClipImage {
  path: string;
  width: number;
  height: number;
}

export interface ClipItem {
  id: number;
  text: string;
  image: ClipImage | null;
  hasFormatting: boolean;
  sourceApp: string | null;
  copiedAt: number;
  pinned: boolean;
}

export interface AppInfo {
  name: string;
  bundleId: string;
}

export interface ClipboardSettings {
  ignoredApps: AppInfo[];
}

export interface PasteOutcome {
  pasted: boolean;
}

export const CLIPBOARD_CHANGED_EVENT = "clipboard://changed";
export const PICKER_SHOWN_EVENT = "picker://shown";

export const clipboardHistory = () => invoke<ClipItem[]>("clipboard_history");
export const copyClip = (id: number) => invoke<void>("clipboard_copy", { id });
export const pasteClip = (id: number, plainText = false) =>
  invoke<PasteOutcome>("clipboard_paste", { id, plainText });
export const togglePin = (id: number) => invoke<void>("clipboard_toggle_pin", { id });
export const deleteClip = (id: number) => invoke<void>("clipboard_delete", { id });
export const clearClips = () => invoke<void>("clipboard_clear");
export const setRecording = (enabled: boolean) => invoke<void>("clipboard_set_recording", { enabled });
export const canPaste = () => invoke<boolean>("clipboard_can_paste");
export const requestPastePermission = () => invoke<boolean>("clipboard_request_paste_permission");
export const clipboardSettings = () => invoke<ClipboardSettings>("clipboard_settings");
export const runningApps = () => invoke<AppInfo[]>("clipboard_running_apps");
export const setAppIgnored = (app: AppInfo, ignored: boolean) =>
  invoke<ClipboardSettings>("clipboard_set_ignored", { bundleId: app.bundleId, name: app.name, ignored });

export const imageSrc = (image: ClipImage) => convertFileSrc(image.path);

export function describeClip(item: ClipItem): string {
  return item.image ? `Ảnh ${item.image.width}×${item.image.height}` : item.text;
}

export function matchesClip(item: ClipItem, query: string): boolean {
  const needle = query.trim().toLowerCase();
  if (!needle) return true;
  const haystack = `${describeClip(item)} ${item.sourceApp ?? ""} ${item.image ? "ảnh image" : ""}`;
  return haystack.toLowerCase().includes(needle);
}

export function pinnedFirst(items: ClipItem[]): ClipItem[] {
  return [...items.filter((item) => item.pinned), ...items.filter((item) => !item.pinned)];
}
