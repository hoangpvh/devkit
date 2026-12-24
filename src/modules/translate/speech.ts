import { useCallback, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { toAppError, type AppError } from "../../lib/errors";
import { useTauriEvent } from "../../lib/useTauriEvent";

const FINISHED_EVENT = "speech://finished";

export const stopSpeaking = () => invoke<void>("speech_stop");

export function useSpeech() {
  const [speakingKey, setSpeakingKey] = useState<string | null>(null);
  const [error, setError] = useState<AppError | null>(null);

  useTauriEvent(FINISHED_EVENT, () => setSpeakingKey(null));

  const toggle = useCallback(
    async (key: string, text: string, language: string) => {
      if (speakingKey === key) {
        await stopSpeaking();
        return;
      }
      try {
        await invoke("speech_speak", { text, language });
        setSpeakingKey(key);
        setError(null);
      } catch (reason) {
        setError(toAppError(reason));
      }
    },
    [speakingKey],
  );

  return { speakingKey, toggle, error };
}
