import { useEffect, useState } from "react";
import { RefreshCw, Search } from "lucide-react";
import { matchesQuery } from "./describe";
import { PortRow } from "./PortRow";
import { usePorts } from "./usePorts";

const ERROR_VISIBLE_MS = 4000;

export function PortsView() {
  const { ports, error, loading, refresh } = usePorts();
  const [query, setQuery] = useState("");
  const [hideSystem, setHideSystem] = useState(true);
  const [actionError, setActionError] = useState<string | null>(null);

  useEffect(() => {
    if (!actionError) return;
    const timer = window.setTimeout(() => setActionError(null), ERROR_VISIBLE_MS);
    return () => window.clearTimeout(timer);
  }, [actionError]);

  const systemCount = ports.filter((port) => port.isSystem).length;
  const visiblePorts = ports.filter(
    (port) => (!hideSystem || !port.isSystem) && matchesQuery(port, query),
  );
  const message = actionError ?? error;

  return (
    <div className="module">
      <div className="toolbar">
        <div className="search">
          <Search size={13} />
          <input
            autoFocus
            placeholder="Tìm port, tiến trình, thư mục…"
            value={query}
            onChange={(event) => setQuery(event.target.value)}
          />
        </div>
        <button className="icon-button" title="Làm mới" onClick={refresh}>
          <RefreshCw size={14} />
        </button>
      </div>

      <ul className="port-list">
        {visiblePorts.map((port) => (
          <PortRow
            key={`${port.pid}:${port.port}`}
            port={port}
            onChanged={refresh}
            onError={setActionError}
          />
        ))}
        {!loading && visiblePorts.length === 0 && (
          <li className="empty">{query ? "Không có port nào khớp" : "Không có port nào đang mở"}</li>
        )}
      </ul>

      {message && <div className="banner error">{message}</div>}

      <footer className="statusbar">
        <span>{visiblePorts.length} port đang lắng nghe</span>
        {systemCount > 0 && (
          <label className="checkbox">
            <input type="checkbox" checked={hideSystem} onChange={(event) => setHideSystem(event.target.checked)} />
            Ẩn {systemCount} của hệ thống
          </label>
        )}
      </footer>
    </div>
  );
}
