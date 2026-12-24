import { openUrl } from "@tauri-apps/plugin-opener";
import { Check, Copy, ExternalLink } from "lucide-react";
import { StopProcessButton } from "../../components/StopProcessButton";
import { toAppError, type AppError } from "../../lib/errors";
import { shortenPath } from "../../lib/format";
import { useTranslator } from "../../lib/preferences";
import { useCopy } from "../../lib/useCopy";
import type { ListeningPort } from "./api";
import { detectFramework, isExposedToNetwork, webUrl } from "./describe";

interface PortRowProps {
  port: ListeningPort;
  onChanged: () => void;
  onError: (error: AppError) => void;
}

export function PortRow({ port, onChanged, onError }: PortRowProps) {
  const t = useTranslator();
  const { copied, copy } = useCopy({ onError });
  const url = webUrl(port);
  const address = url ?? `localhost:${port.port}`;
  const framework = detectFramework(port);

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
          <span className="port-pid">PID {port.pid}</span>
          {port.cwd && (
            <span className="port-folder">
              <bdi>{shortenPath(port.cwd)}</bdi>
            </span>
          )}
        </div>
      </div>

      <div className="port-actions">
        {url && (
          <button
            className="icon-button"
            title={t("ports.open", { url })}
            onClick={() => openUrl(url).catch((reason) => onError(toAppError(reason)))}
          >
            <ExternalLink size={14} />
          </button>
        )}
        <button className="icon-button" title={t("ports.copyAddress", { address })} onClick={() => copy(address)}>
          {copied ? <Check size={14} /> : <Copy size={14} />}
        </button>
        <StopProcessButton pids={[port.pid]} onChanged={onChanged} onError={onError} />
      </div>
    </li>
  );
}
