import { StopProcessButton } from "../../components/StopProcessButton";
import type { AppError } from "../../lib/errors";
import { useTranslator } from "../../lib/preferences";
import type { AppUsage } from "./api";
import { formatMemory, formatPercent } from "./format";

interface AppRowProps {
  app: AppUsage;
  onChanged: () => void;
  onError: (error: AppError) => void;
}

export function AppRow({ app, onChanged, onError }: AppRowProps) {
  const t = useTranslator();
  const processCount = app.pids.length;

  return (
    <li className="app-row" title={`PID ${app.pids.join(", ")}`}>
      <div className="app-name">
        <span className="process-name">{app.name}</span>
        {processCount > 1 && <span className="tag">×{processCount}</span>}
      </div>
      <span className="app-value">{formatPercent(app.cpuPercent)}</span>
      <span className="app-value">{formatMemory(t, app.memory)}</span>
      <div className="port-actions">
        <StopProcessButton pids={app.pids} onChanged={onChanged} onError={onError} />
      </div>
    </li>
  );
}
