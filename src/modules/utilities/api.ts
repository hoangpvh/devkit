import { invoke } from "@tauri-apps/api/core";

export interface KeylockStatus {
  locked: boolean;
  unlocksAtMs: number | null;
}

export interface AwakeStatus {
  active: boolean;
  keepDisplayOn: boolean;
  endsAtMs: number | null;
}

export const KEYLOCK_CHANGED_EVENT = "keylock://changed";
export const AWAKE_CHANGED_EVENT = "awake://changed";

export const lockKeyboard = (seconds: number) => invoke<KeylockStatus>("keylock_lock", { seconds });
export const unlockKeyboard = () => invoke<void>("keylock_unlock");
export const keylockStatus = () => invoke<KeylockStatus>("keylock_status");

export const startAwake = (minutes: number | null, keepDisplayOn: boolean) =>
  invoke<AwakeStatus>("awake_start", { minutes, keepDisplayOn });
export const stopAwake = () => invoke<AwakeStatus>("awake_stop");
export const awakeStatus = () => invoke<AwakeStatus>("awake_status");
