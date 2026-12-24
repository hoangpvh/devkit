import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { toAppError, type AppError } from "../lib/errors";
import { useTauriEvent } from "../lib/useTauriEvent";

const AVAILABLE_EVENT = "updates://available";
const PROGRESS_EVENT = "updates://progress";

export interface AvailableUpdate {
  version: string;
  notes: string | null;
}

export type UpdateStage = "idle" | "checking" | "current" | "installing";

/** Builds without an update address, such as development builds, can't look for updates. */
export function useUpdatesSupported(): boolean {
  const [supported, setSupported] = useState(false);
  useEffect(() => {
    void invoke<boolean>("updates_supported").then(setSupported);
  }, []);
  return supported;
}

export function useUpdates() {
  const [update, setUpdate] = useState<AvailableUpdate | null>(null);
  const [stage, setStage] = useState<UpdateStage>("idle");
  const [progress, setProgress] = useState<number | null>(null);
  const [error, setError] = useState<AppError | null>(null);

  useEffect(() => {
    void invoke<AvailableUpdate | null>("updates_found").then(setUpdate);
  }, []);
  useTauriEvent<AvailableUpdate>(AVAILABLE_EVENT, setUpdate);
  useTauriEvent<number | null>(PROGRESS_EVENT, setProgress);

  const check = useCallback(async () => {
    setStage("checking");
    setError(null);
    try {
      const found = await invoke<AvailableUpdate | null>("updates_check");
      setUpdate(found);
      setStage(found ? "idle" : "current");
    } catch (reason) {
      setError(toAppError(reason));
      setStage("idle");
    }
  }, []);

  const install = useCallback(async () => {
    setStage("installing");
    setProgress(null);
    setError(null);
    try {
      await invoke("updates_install");
    } catch (reason) {
      setError(toAppError(reason));
      setStage("idle");
    }
  }, []);

  return { update, stage, progress, error, check, install };
}
