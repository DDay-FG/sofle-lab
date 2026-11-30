import { useCallback, useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import {
  bootloaderVolume,
  dockerStatus,
  flashArtifact,
  listArtifacts,
  listTargets,
  runBuild,
  startDocker,
  type ArtifactInfo,
  type BuildDone,
  type DockerStatus,
  type Target,
} from "../lib/ipc";

export default function Build() {
  const [docker, setDocker] = useState<DockerStatus | null>(null);
  const [targets, setTargets] = useState<Target[]>([]);
  const [artifacts, setArtifacts] = useState<ArtifactInfo[]>([]);
  const [volume, setVolume] = useState<string | null>(null);
  const [log, setLog] = useState<string[]>([]);
  const [building, setBuilding] = useState<string | null>(null);
  const [note, setNote] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const logRef = useRef<HTMLPreElement>(null);

  const refresh = useCallback(() => {
    dockerStatus().then(setDocker).catch(() => setDocker(null));
    listTargets().then(setTargets).catch((e) => setError(String(e)));
    listArtifacts().then(setArtifacts).catch(() => {});
    bootloaderVolume().then(setVolume).catch(() => {});
  }, []);

  useEffect(refresh, [refresh]);

  useEffect(() => {
    const unlistenLog = listen<string>("build://log", (e) => {
      setLog((prev) => [...prev.slice(-799), e.payload]);
    });
    const unlistenDone = listen<BuildDone>("build://done", (e) => {
      setBuilding(null);
      if (e.payload.ok) setNote(`Build done: ${e.payload.artifact ?? ""}`);
      else setError(e.payload.error ?? "build failed");
      listArtifacts().then(setArtifacts).catch(() => {});
    });
    const volumePoll = setInterval(() => {
      bootloaderVolume().then(setVolume).catch(() => {});
    }, 1500);
    return () => {
      unlistenLog.then((f) => f());
      unlistenDone.then((f) => f());
      clearInterval(volumePoll);
    };
  }, []);

  useEffect(() => {
    logRef.current?.scrollTo(0, logRef.current.scrollHeight);
  }, [log]);

  const startBuild = (t: Target) => {
    setLog([]);
    setNote(null);
    setError(null);
    setBuilding(t.artifactName);
    runBuild(t.artifactName).catch((e) => {
      setError(String(e));
      setBuilding(null);
    });
  };

  const doFlash = (a: ArtifactInfo) => {
    setNote(null);
    setError(null);
    flashArtifact(a.path)
      .then(() => setNote(`${a.name} copied to the bootloader volume.`))
      .catch((e) => setError(String(e)));
  };

  return (
    <div className="buildView">
      <div className="gitHead">
        <h2 className="viewTitle">Build and flash</h2>
        <button className="pickerClose" onClick={refresh}>
          Refresh
        </button>
        {docker && (
          <span className={docker.daemonRunning ? "chipOk" : "chipWarn"}>
            {docker.daemonRunning
              ? "Docker running"
              : docker.installed
                ? "Docker stopped"
                : "Docker missing"}
          </span>
        )}
        {docker && docker.installed && !docker.daemonRunning && (
          <button
            className="pushBtn"
            onClick={() => {
              startDocker().catch((e) => setError(String(e)));
              setNote("Starting Docker Desktop; give it a moment, then Refresh.");
            }}
          >
            Start Docker
          </button>
        )}
        <span className={volume ? "chipOk" : "chipDim"}>
          {volume ? `Bootloader: ${volume}` : "No bootloader volume"}
        </span>
      </div>

      {error && <div className="errorBanner">{error}</div>}
      {note && <div className="noteBanner">{note}</div>}

      <div className="targetList">
        {targets.map((t) => (
          <div key={t.artifactName} className="targetRow">
            <div>
              <span className="targetName">{t.artifactName}</span>
              <span className="dim" style={{ marginLeft: 10 }}>
                {t.board} · {t.shield}
                {t.snippet ? ` · ${t.snippet}` : ""}
              </span>
            </div>
            <button
              className="applyBtn"
              disabled={building !== null || !docker?.daemonRunning}
              onClick={() => startBuild(t)}
            >
              {building === t.artifactName ? "Building" : "Build"}
            </button>
          </div>
        ))}
      </div>

      {artifacts.length > 0 && (
        <div className="targetList">
          {artifacts.map((a) => (
            <div key={a.path} className="targetRow">
              <div>
                <span className="targetName">{a.name}</span>
                <span className="dim" style={{ marginLeft: 10 }}>
                  {a.name.startsWith("sofle_left")
                    ? "flash the LEFT half"
                    : a.name.startsWith("sofle_right")
                      ? "flash the RIGHT half"
                      : "settings reset, either half"}
                </span>
              </div>
              <button className="pushBtn" disabled={!volume} onClick={() => doFlash(a)}>
                Flash
              </button>
            </div>
          ))}
        </div>
      )}

      {(log.length > 0 || building) && (
        <pre className="diffView buildLog" ref={logRef}>
          {log.join("\n")}
        </pre>
      )}
    </div>
  );
}
