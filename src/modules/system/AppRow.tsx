import { useEffect, useState } from "react";
import { X, Zap } from "lucide-react";
import { killProcess } from "../ports/api";
import type { AppUsage } from "./api";
import { formatBytes, formatPercent } from "./format";

type KillStage = "idle" | "confirm" | "sent";

const CONFIRM_TIMEOUT_MS = 3000;
const RECHECK_AFTER_KILL_MS = 700;

interface AppRowProps {
  app: AppUsage;
  onChanged: () => void;
  onError: (message: string) => void;
}

async function killAll(pids: number[], force: boolean) {
  const results = await Promise.allSettled(pids.map((pid) => killProcess(pid, force)));
  const failures = results.filter((result) => result.status === "rejected");
  if (failures.length === results.length) throw failures[0].reason;
}

export function AppRow({ app, onChanged, onError }: AppRowProps) {
  const [killStage, setKillStage] = useState<KillStage>("idle");

  useEffect(() => {
    if (killStage !== "confirm") return;
    const timer = window.setTimeout(() => setKillStage("idle"), CONFIRM_TIMEOUT_MS);
    return () => window.clearTimeout(timer);
  }, [killStage]);

  async function kill(force: boolean) {
    try {
      await killAll(app.pids, force);
      setKillStage("sent");
      window.setTimeout(onChanged, RECHECK_AFTER_KILL_MS);
    } catch (reason) {
      setKillStage("idle");
      onError(String(reason));
    }
  }

  const processCount = app.pids.length;

  return (
    <li className="app-row" title={`PID ${app.pids.join(", ")}`}>
      <div className="app-name">
        <span className="process-name">{app.name}</span>
        {processCount > 1 && <span className="tag">×{processCount}</span>}
      </div>
      <span className="app-value">{formatPercent(app.cpuPercent)}</span>
      <span className="app-value">{formatBytes(app.memory)}</span>
      <div className="port-actions">
        {killStage === "idle" && (
          <button
            className="icon-button danger"
            title={processCount > 1 ? `Tắt cả ${processCount} tiến trình` : "Tắt tiến trình"}
            onClick={() => setKillStage("confirm")}
          >
            <X size={15} />
          </button>
        )}
        {killStage === "confirm" && (
          <button className="pill-button danger" onClick={() => kill(false)}>
            Tắt?
          </button>
        )}
        {killStage === "sent" && (
          <button className="pill-button danger" title="Gửi SIGKILL" onClick={() => kill(true)}>
            <Zap size={12} /> Buộc tắt
          </button>
        )}
      </div>
    </li>
  );
}
