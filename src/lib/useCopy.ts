import type { AppError } from "./errors";
import { useTransientFlag } from "./useTransientFlag";

const FEEDBACK_MS = 1200;

export function useCopy({ onError }: { onError: (error: AppError) => void }) {
  const [copied, flashCopied] = useTransientFlag(FEEDBACK_MS);
  const copy = (text: string) =>
    navigator.clipboard.writeText(text).then(flashCopied, () => onError({ code: "clipboardWrite" }));
  return { copied, copy };
}
