import { useCallback, useEffect, useState } from "react";
import {
  getRepoConfig,
  setRepoPath,
  usbStatus,
  useSampleRepo,
  type RepoConfig,
  type UsbStatus,
} from "./lib/ipc";
import Board from "./views/Board";
import GitPanel from "./views/GitPanel";
import Build from "./views/Build";
import Counter from "./views/Counter";
import Tweaks from "./views/Tweaks";

type ViewId = "board" | "tweaks" | "build" | "git" | "counter";

const NAV: Array<{ id: ViewId; label: string }> = [
  { id: "board", label: "Board" },
  { id: "tweaks", label: "Tweaks" },
  { id: "build", label: "Build" },
  { id: "git", label: "Git" },
  { id: "counter", label: "Counter" },
];

export default function App() {
  const [view, setView] = useState<ViewId>("board");
  const [usb, setUsb] = useState<UsbStatus | null>(null);
  const [repoCfg, setRepoCfg] = useState<RepoConfig | null>(null);
  const [repoInput, setRepoInput] = useState("");
  const [repoError, setRepoError] = useState<string | null>(null);
  const [repoBusy, setRepoBusy] = useState(false);
  const [repoVersion, setRepoVersion] = useState(0);

  const loadConfig = useCallback(() => {
    getRepoConfig()
      .then((cfg) => {
        setRepoCfg(cfg);
        setRepoInput(cfg.repoPath);
      })
      .catch(() => {});
  }, []);

  useEffect(loadConfig, [loadConfig]);

  useEffect(() => {
    const check = () => usbStatus().then(setUsb).catch(() => setUsb(null));
    check();
    const t = setInterval(check, 2000);
    return () => clearInterval(t);
  }, []);

  const applyRepoPath = () => {
    setRepoBusy(true);
    setRepoError(null);
    setRepoPath(repoInput)
      .then((cfg) => {
        setRepoCfg(cfg);
        setRepoInput(cfg.repoPath);
        setRepoVersion((v) => v + 1);
      })
      .catch((e) => setRepoError(String(e)))
      .finally(() => setRepoBusy(false));
  };

  const resetToSample = () => {
    setRepoBusy(true);
    setRepoError(null);
    useSampleRepo()
      .then((cfg) => {
        setRepoCfg(cfg);
        setRepoInput(cfg.repoPath);
        setRepoVersion((v) => v + 1);
      })
      .catch((e) => setRepoError(String(e)))
      .finally(() => setRepoBusy(false));
  };

  return (
    <div className="appShell">
      <aside className="sideNav">
        <div className="brand">sofle-lab</div>
        {NAV.map((n) => (
          <button
            key={n.id}
            className={view === n.id ? "navItem active" : "navItem"}
            onClick={() => setView(n.id)}
          >
            {n.label}
          </button>
        ))}
        <div
          className={usb?.sofleConnected ? "usbChip on" : "usbChip"}
          title={
            usb?.sofleConnected
              ? `${usb.product} over USB${usb.serialPorts.length ? ` · ${usb.serialPorts.join(", ")}` : ""}`
              : "Plug the left half in over USB-C for live work; either half for flashing."
          }
        >
          <span className="usbDot" />
          {usb?.sofleConnected ? `USB: ${usb.product}` : "USB: no board"}
        </div>
      </aside>
      <main className="content">
        <div className="repoBar">
          <span className="repoBarLabel">ZMK repo</span>
          <input
            className="repoInput"
            value={repoInput}
            placeholder="/path/to/zmk-config or /path/to/sofle.keymap"
            spellCheck={false}
            disabled={repoBusy || Boolean(repoCfg?.envOverride)}
            onChange={(e) => setRepoInput(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Enter") applyRepoPath();
            }}
          />
          {repoCfg?.envOverride ? (
            <span className="chipDim" title="Controlled by SOFLE_LAB_REPO environment variable">
              SOFLE_LAB_REPO
            </span>
          ) : (
            <>
              <button
                className="pickerClose"
                disabled={repoBusy || repoInput.trim() === (repoCfg?.repoPath ?? "")}
                onClick={applyRepoPath}
              >
                Open
              </button>
              {!repoCfg?.isSample && (
                <button className="pickerClose" disabled={repoBusy} onClick={resetToSample}>
                  Use sample
                </button>
              )}
              {repoCfg?.isSample && <span className="chipOk">Bundled sample</span>}
            </>
          )}
        </div>
        {repoError && (
          <div className="errorBanner" style={{ maxWidth: 1100, marginBottom: 14 }}>
            {repoError}{" "}
            <button className="pickerClose" onClick={() => setRepoError(null)}>
              Dismiss
            </button>
          </div>
        )}
        {view === "board" && <Board key={`board-${repoVersion}`} />}
        {view === "tweaks" && <Tweaks key={`tweaks-${repoVersion}`} />}
        {view === "build" && <Build key={`build-${repoVersion}`} />}
        {view === "git" && <GitPanel key={`git-${repoVersion}`} />}
        {view === "counter" && <Counter />}
      </main>
    </div>
  );
}
