import { openUrl } from "@tauri-apps/plugin-opener";
import { Check, Copy, ExternalLink } from "lucide-react";
import { StopProcessButton } from "../../components/StopProcessButton";
import type { AppError } from "../../lib/errors";
import { shortenPath } from "../../lib/format";
import { useTranslator } from "../../lib/preferences";
import { useTransientFlag } from "../../lib/useTransientFlag";
import type { ListeningPort } from "./api";
import { detectFramework, isExposedToNetwork } from "./describe";

const COPIED_FEEDBACK_MS = 1200;

interface PortRowProps {
  port: ListeningPort;
  onChanged: () => void;
  onError: (error: AppError) => void;
}

export function PortRow({ port, onChanged, onError }: PortRowProps) {
  const t = useTranslator();
  const [copied, flashCopied] = useTransientFlag(COPIED_FEEDBACK_MS);
  const url = `http://localhost:${port.port}`;
  const framework = detectFramework(port);

  async function copyUrl() {
    await navigator.clipboard.writeText(url);
    flashCopied();
  }

  return (
    <li className="port-row" title={port.command}>
      <div className="port-number">{port.port}</div>

      <div className="port-info">
        <div className="port-title">
          <span className="process-name">{port.process}</span>
          {framework && <span className="tag">{framework}</span>}
          {isExposedToNetwork(port) && (
            <span className="tag warn" title={t("ports.lan")}>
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
        <button className="icon-button" title={t("ports.open", { url })} onClick={() => openUrl(url)}>
          <ExternalLink size={14} />
        </button>
        <button className="icon-button" title={t("ports.copyUrl")} onClick={copyUrl}>
          {copied ? <Check size={14} /> : <Copy size={14} />}
        </button>
        <StopProcessButton pids={[port.pid]} onChanged={onChanged} onError={onError} />
      </div>
    </li>
  );
}
