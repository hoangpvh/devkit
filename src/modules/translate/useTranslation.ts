import { useCallback, useEffect, useRef, useState } from "react";
import { toAppError, type AppError } from "../../lib/errors";
import { translateAuto, type Translation } from "./api";
import { AUTO } from "./languages";

const TARGET_STORAGE_KEY = "devkit.translate.target";
const DEBOUNCE_MS = 500;

interface Outcome {
  request: string;
  translation: Translation | null;
  error: AppError | null;
}

const requestKey = (source: string, target: string) => `${target}\n${source}`;

export function useTranslation(source: string, allowed: boolean, debounceMs = DEBOUNCE_MS) {
  const [target, setTargetState] = useState(() => localStorage.getItem(TARGET_STORAGE_KEY) ?? AUTO);
  const [outcome, setOutcome] = useState<Outcome | null>(null);
  const latestRequest = useRef("");

  const wanted = allowed && source.trim() !== "";
  const request = requestKey(source, target);
  const settled = outcome?.request === request ? outcome : null;

  const run = useCallback(async (text: string, language: string) => {
    const key = requestKey(text, language);
    latestRequest.current = key;
    setOutcome(null);
    const next = await translateAuto(text, language).then(
      (translation) => ({ request: key, translation, error: null }),
      (reason) => ({ request: key, translation: null, error: toAppError(reason) }),
    );
    if (latestRequest.current === key) setOutcome(next);
  }, []);

  useEffect(() => {
    if (!wanted) return;
    const timer = window.setTimeout(() => run(source, target), debounceMs);
    return () => window.clearTimeout(timer);
  }, [source, target, wanted, debounceMs, run]);

  function setTarget(next: string) {
    localStorage.setItem(TARGET_STORAGE_KEY, next);
    setTargetState(next);
  }

  return {
    target,
    setTarget,
    result: wanted ? (settled?.translation ?? null) : null,
    error: wanted ? (settled?.error ?? null) : null,
    loading: wanted && !settled,
    retry: () => run(source, target),
  };
}
