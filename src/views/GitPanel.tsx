import { useCallback, useEffect, useState } from "react";
import { gitCommit, gitDiff, gitPush, gitStatus, type FileStatus } from "../lib/ipc";

export default function GitPanel() {
  const [files, setFiles] = useState<FileStatus[]>([]);
  const [diff, setDiff] = useState("");
  const [checked, setChecked] = useState<Set<string>>(new Set());
  const [message, setMessage] = useState("keymap: adjust bindings via sofleLab");
  const [busy, setBusy] = useState(false);
  const [note, setNote] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(() => {
    setError(null);
    Promise.all([gitStatus(), gitDiff()])
      .then(([f, d]) => {
        setFiles(f);
        setDiff(d);
        setChecked(new Set(f.map((x) => x.path)));
      })
      .catch((e) => setError(String(e)));
  }, []);

  useEffect(refresh, [refresh]);

  const toggle = (path: string) => {
    const next = new Set(checked);
    if (next.has(path)) next.delete(path);
    else next.add(path);
    setChecked(next);
  };

  const doCommit = () => {
    setBusy(true);
    setNote(null);
    setError(null);
    gitCommit([...checked], message)
      .then((id) => {
        setNote(`Committed ${id}.`);
        refresh();
      })
      .catch((e) => setError(String(e)))
      .finally(() => setBusy(false));
  };

  const doPush = () => {
    setBusy(true);
    setNote(null);
    setError(null);
    gitPush()
      .then(() => setNote("Pushed to origin."))
      .catch((e) => setError(String(e)))
      .finally(() => setBusy(false));
  };

  return (
    <div className="gitView">
      <div className="gitHead">
        <h2 className="viewTitle">Working tree</h2>
        <button className="pickerClose" onClick={refresh}>
          Refresh
        </button>
      </div>

      {error && <div className="errorBanner">{error}</div>}
      {note && <div className="noteBanner">{note}</div>}

      {files.length === 0 ? (
        <p className="dim">Clean. Nothing to commit.</p>
      ) : (
        <>
          <div className="fileList">
            {files.map((f) => (
              <label key={f.path} className="fileRow">
                <input
                  type="checkbox"
                  checked={checked.has(f.path)}
                  onChange={() => toggle(f.path)}
                />
                <span className="mono">{f.path}</span>
                <span className={`stateTag ${f.state}`}>{f.state}</span>
              </label>
            ))}
          </div>
          <div className="commitRow">
            <input
              className="commitMsg"
              value={message}
              onChange={(e) => setMessage(e.target.value)}
              spellCheck={false}
            />
            <button className="applyBtn" disabled={busy || checked.size === 0} onClick={doCommit}>
              Commit {checked.size} file{checked.size === 1 ? "" : "s"}
            </button>
            <button className="pushBtn" disabled={busy} onClick={doPush}>
              Push
            </button>
          </div>
        </>
      )}

      {diff && (
        <pre className="diffView">
          {diff.split("\n").map((line, i) => (
            <span
              key={i}
              className={
                line.startsWith("+") && !line.startsWith("+++")
                  ? "diffAdd"
                  : line.startsWith("-") && !line.startsWith("---")
                    ? "diffDel"
                    : line.startsWith("@@")
                      ? "diffHunk"
                      : undefined
              }
            >
              {line}
              {"\n"}
            </span>
          ))}
        </pre>
      )}
    </div>
  );
}
