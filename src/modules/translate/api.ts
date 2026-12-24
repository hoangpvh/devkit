import { invoke } from "@tauri-apps/api/core";

export interface Translation {
  text: string;
  detected: string;
}

export interface PendingTranslation {
  text: string | null;
  needsPermission: boolean;
}

export const TRANSLATE_PENDING_EVENT = "translate://pending";

export const translate = (text: string, target: string) =>
  invoke<Translation>("translate", { text, target });

export const takePendingTranslation = () => invoke<PendingTranslation | null>("translate_take_pending");

export const savedEmail = () => invoke<string | null>("translate_email");

export const saveEmail = (email: string) => invoke<string | null>("translate_set_email", { email });

export async function translateAuto(text: string, target: string): Promise<Translation> {
  if (target !== "auto") return translate(text, target);
  const toVietnamese = await translate(text, "vi");
  return toVietnamese.detected.startsWith("vi") ? translate(text, "en") : toVietnamese;
}
