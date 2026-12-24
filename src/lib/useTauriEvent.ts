import { useEffect, useRef } from "react";
import { listen } from "@tauri-apps/api/event";

export function useTauriEvent<T>(event: string, handler: (payload: T) => void) {
  const handlerRef = useRef(handler);
  handlerRef.current = handler;

  useEffect(() => {
    const unlisten = listen<T>(event, ({ payload }) => handlerRef.current(payload));
    return () => {
      unlisten.then((dispose) => dispose());
    };
  }, [event]);
}
