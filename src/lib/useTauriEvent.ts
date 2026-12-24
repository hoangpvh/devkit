import { useEffect, useEffectEvent } from "react";
import { listen } from "@tauri-apps/api/event";

export function useTauriEvent<T>(event: string, handler: (payload: T) => void) {
  const onEvent = useEffectEvent(handler);

  useEffect(() => {
    const unlisten = listen<T>(event, ({ payload }) => onEvent(payload));
    return () => {
      void unlisten.then((dispose) => dispose());
    };
  }, [event]);
}
