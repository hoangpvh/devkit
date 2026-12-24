import { useEffect, useEffectEvent } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";

export function useWindowFocus(onChange: (focused: boolean) => void) {
  const handleChange = useEffectEvent(onChange);

  useEffect(() => {
    const unlisten = getCurrentWindow().onFocusChanged(({ payload: focused }) => handleChange(focused));
    return () => {
      void unlisten.then((dispose) => dispose());
    };
  }, []);
}
