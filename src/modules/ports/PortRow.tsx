import { useEffect, useState } from "react";
import { openUrl } from "@tauri-apps/plugin-opener";
import { Check, Copy, ExternalLink, X, Zap } from "lucide-react";
import { killProcess, type ListeningPort } from "./api";
import { shortenPath } from "../../lib/format";
import { detectFramework, isExposedToNetwork } from "./describe";

type KillStage = "idle" | "confirm" | "sent";

const CONFIRM_TIMEOUT_MS = 3000;
const COPIED_FEEDBACK_MS = 1200;
const RECHECK_AFTER_KILL_MS = 700;

interface PortRowProps {
  port: ListeningPort;
  onChanged: () => void;
  onError: (message: string) => void;
}

export function PortRow({ port, onChanged, onError }: PortRowProps) {
  const [killStage, setKillStage] = useState<KillStage>("idle");
  const [copied, setCopied] = useState(false);
  const url = `http://localhost:${port.port}`;
  const framework = detectFramework(port);

  useEffect(() => {
    if (killStage !== "confirm") return;
    const timer = window.setTimeout(() => setKillStage("idle"), CONFIRM_TIMEOUT_MS);
    return () => window.clearTimeout(timer);
  }, [killStage]);

  async function kill(force: boolean) {
    try {
      await killProcess(port.pid, force);
      setKillStage("sent");
      window.setTimeout(onChanged, RECHECK_AFTER_KILL_MS);
    } catch (reason) {
      setKillStage("idle");
      onError(String(reason));
    }
  }

  async function copyUrl() {
    await navigator.clipboard.writeText(url);
    setCopied(true);
    window.setTimeout(() => setCopied(false), COPIED_FEEDBACK_MS);
  }

  return (
    <li className="port-row" title={port.command}>
      <div className="port-number">{port.port}</div>

      <div className="port-info">
        <div className="port-title">
          <span className="process-name">{port.process}</span>
          {framework && <span className="tag">{framework}</span>}
          {isExposedToNetwork(port) && (
            <span className="tag warn" title="Lắng nghe trên mọi địa chỉ: máy khác trong mạng LAN có thể truy cập">
              LAN
            </span>
          )}
        </div>
        <div className="port-meta">
          PID {port.pid}
          {port.cwd && <> · {shortenPath(port.cwd)}</>}
        </div>
      </div>

      <div className="port-actions">
        <button className="icon-button" title={`Mở ${url}`} onClick={() => openUrl(url)}>
          <ExternalLink size={14} />
        </button>
        <button className="icon-button" title="Copy URL" onClick={copyUrl}>
          {copied ? <Check size={14} /> : <Copy size={14} />}
        </button>
        {killStage === "idle" && (
          <button className="icon-button danger" title="Tắt tiến trình" onClick={() => setKillStage("confirm")}>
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
