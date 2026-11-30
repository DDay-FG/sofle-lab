import { useCallback, useEffect, useState } from "react";
import {
  counterInstall,
  counterStatus,
  counterUninstall,
  openInputMonitoring,
  type CounterStatus,
} from "../lib/ipc";

const STATE_COPY: Record<string, string> = {
  running: "Running and counting.",
  awaitingPermission: "Waiting for the Input Monitoring permission.",
  starting: "Installed; first heartbeat pending.",
  stopped: "Installed but stopped.",
  notInstalled: "Not installed.",
};

export default function Counter() {
  const [status, setStatus] = useState<CounterStatus | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const refresh = useCallback(() => {
    counterStatus()
      .then((s) => {
        setStatus(s);
        setError(null);
      })
      .catch((e) => setError(String(e)));
  }, []);

  useEffect(() => {
    refresh();
    const t = setInterval(refresh, 5000);
    return () => clearInterval(t);
  }, [refresh]);

  const act = (fn: () => Promise<void>) => {
    setBusy(true);
    setError(null);
    fn()
      .then(refresh)
      .catch((e) => setError(String(e)))
      .finally(() => setBusy(false));
  };

  const running = status?.state === "running" && status.heartbeatFresh;

  return (
    <div className="gitView">
      <div className="gitHead">
        <h2 className="viewTitle">Key counter</h2>
        {status && (
          <span className={running ? "chipOk" : status.installed ? "chipWarn" : "chipDim"}>
            {STATE_COPY[status.state] ?? status.state}
          </span>
        )}
      </div>

      {error && <div className="errorBanner">{error}</div>}

      <div className="fileList" style={{ padding: "16px 18px", maxWidth: 640 }}>
        <p style={{ marginTop: 0 }}>
          A small always-on helper counts your keystrokes. Phase 2 turns these counts into
          heatmaps and layout proposals.
        </p>
        <p>
          <strong style={{ fontWeight: 500 }}>It records:</strong> a count per key, per
          keyboard (Sofle, built-in, other), and per frontmost app, per minute.
        </p>
        <p>
          <strong style={{ fontWeight: 500 }}>It never records:</strong> the order of your
          keys, the text you type, or window titles. The data stays in one local file:
          ~/Library/Application Support/sofleLab/counts.db.
        </p>
        <p className="dim">
          macOS asks for the Input Monitoring permission the first time it runs. You can
          stop and remove the helper here at any time.
        </p>
        {status && (
          <p>
            Counted in the last 24 hours:{" "}
            <span className="mono">{status.dayCount.toLocaleString()}</span>
          </p>
        )}
        <div style={{ display: "flex", gap: 10, marginTop: 12 }}>
          {!status?.installed ? (
            <button className="applyBtn" disabled={busy} onClick={() => act(counterInstall)}>
              Install and start
            </button>
          ) : (
            <button className="pushBtn" disabled={busy} onClick={() => act(counterUninstall)}>
              Stop and remove
            </button>
          )}
          <button className="pickerClose" onClick={() => openInputMonitoring()}>
            Open Input Monitoring settings
          </button>
          <button className="pickerClose" onClick={refresh}>
            Refresh
          </button>
        </div>
      </div>
    </div>
  );
}
