import { useEffect, useState } from "react";
import { X, Zap } from "lucide-react";
import { toAppError, type AppError } from "../lib/errors";
import { useTranslator } from "../lib/preferences";
import { killProcess } from "../modules/ports/api";

type Stage = "idle" | "confirm" | "sent";

const CONFIRM_TIMEOUT_MS = 3000;
const RECHECK_AFTER_MS = 700;

interface StopProcessButtonProps {
  pids: number[];
  onChanged: () => void;
  onError: (error: AppError) => void;
}

async function stopAll(pids: number[], force: boolean) {
  const results = await Promise.allSettled(pids.map((pid) => killProcess(pid, force)));
  const failures = results.filter((result) => result.status === "rejected");
  if (failures.length === results.length) throw failures[0].reason;
}

export function StopProcessButton({ pids, onChanged, onError }: StopProcessButtonProps) {
  const t = useTranslator();
  const [stage, setStage] = useState<Stage>("idle");

  useEffect(() => {
    if (stage !== "confirm") return;
    const timer = window.setTimeout(() => setStage("idle"), CONFIRM_TIMEOUT_MS);
    return () => window.clearTimeout(timer);
  }, [stage]);

  async function stop(force: boolean) {
    try {
      await stopAll(pids, force);
      setStage("sent");
      window.setTimeout(onChanged, RECHECK_AFTER_MS);
    } catch (reason) {
      setStage("idle");
      onError(toAppError(reason));
    }
  }

  if (stage === "confirm") {
    return (
      <button className="pill-button danger" onClick={() => stop(false)}>
        {t("process.confirm")}
      </button>
    );
  }
  if (stage === "sent") {
    return (
      <button className="pill-button danger" title={t("process.forceHint")} onClick={() => stop(true)}>
        <Zap size={12} /> {t("process.force")}
      </button>
    );
  }
  return (
    <button
      className="icon-button danger"
      title={pids.length > 1 ? t("process.stopAll", { count: pids.length }) : t("ports.stop")}
      onClick={() => setStage("confirm")}
    >
      <X size={15} />
    </button>
  );
}
