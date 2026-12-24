import { useCallback, useEffect, useState } from "react";
import type { AppError } from "../../lib/errors";
import { useTauriEvent } from "../../lib/useTauriEvent";
import { CLIPBOARD_CHANGED_EVENT, SAVE_FAILED_EVENT, clipboardHistory, pinnedFirst, type ClipItem } from "./api";

export function useClipboardHistory() {
  const [items, setItems] = useState<ClipItem[] | null>(null);
  const [saveError, setSaveError] = useState<AppError | null>(null);
  const refresh = useCallback(() => {
    void clipboardHistory().then((history) => setItems(pinnedFirst(history)));
  }, []);

  useEffect(refresh, [refresh]);
  useTauriEvent(CLIPBOARD_CHANGED_EVENT, refresh);
  useTauriEvent<AppError>(SAVE_FAILED_EVENT, setSaveError);
  return { items, saveError, refresh };
}
