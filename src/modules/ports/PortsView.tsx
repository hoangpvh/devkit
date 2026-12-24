import { useState } from "react";
import { RefreshCw, Search } from "lucide-react";
import { ErrorBanner, ErrorText } from "../../components/ErrorText";
import { useTranslator } from "../../lib/preferences";
import { useTransientError } from "../../lib/useTransientError";
import { matchesQuery } from "./describe";
import { PortRow } from "./PortRow";
import { usePorts } from "./usePorts";

export function PortsView() {
  const t = useTranslator();
  const { ports, error, refresh } = usePorts();
  const [query, setQuery] = useState("");
  const [hideSystem, setHideSystem] = useState(true);
  const { error: actionError, setError: setActionError } = useTransientError();

  const systemCount = ports?.filter((port) => port.isSystem).length ?? 0;
  const onlySystemPorts = hideSystem && systemCount > 0;
  const visiblePorts = (ports ?? []).filter(
    (port) => (!hideSystem || !port.isSystem) && matchesQuery(port, query),
  );

  return (
    <div className="module">
      <div className="toolbar">
        <div className="search">
          <Search size={13} />
          <input
            autoFocus
            placeholder={t("ports.search")}
            value={query}
            onChange={(event) => setQuery(event.target.value)}
          />
        </div>
        <button className="icon-button" title={t("ports.refresh")} onClick={refresh}>
          <RefreshCw size={14} />
        </button>
      </div>

      <ul className="port-list">
        {visiblePorts.map((port) => (
          <PortRow key={`${port.pid}:${port.port}`} port={port} onChanged={refresh} onError={setActionError} />
        ))}
        {!ports && (
          <li className="empty">{error ? <ErrorText error={error} onRetry={refresh} /> : t("ports.loading")}</li>
        )}
        {ports && visiblePorts.length === 0 && (
          <li className="empty">{query.trim() ? t("ports.noMatch") : t(onlySystemPorts ? "ports.onlySystem" : "ports.none")}</li>
        )}
      </ul>

      <ErrorBanner error={actionError ?? (ports && error)} />

      <footer className="statusbar">
        <span>{ports && t.plural("ports.count", visiblePorts.length)}</span>
        {systemCount > 0 && (
          <label className="checkbox">
            <input type="checkbox" checked={hideSystem} onChange={(event) => setHideSystem(event.target.checked)} />
            {t.plural("ports.hideSystem", systemCount)}
          </label>
        )}
      </footer>
    </div>
  );
}
