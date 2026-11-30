import { useCallback, useEffect, useState } from "react";
import { applyEdits, loadKeymap, type KeymapModel } from "../lib/ipc";
import { PRESETS, presetRows, presetState, type Preset } from "../lib/presets";

const STATE_LABEL = {
  applied: "Applied",
  factory: "Factory",
  custom: "Custom",
} as const;

export default function Tweaks() {
  const [model, setModel] = useState<KeymapModel | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [note, setNote] = useState<string | null>(null);
  const [busy, setBusy] = useState<string | null>(null);

  const refresh = useCallback(() => {
    loadKeymap()
      .then((m) => {
        setModel(m);
        setError(null);
      })
      .catch((e) => setError(String(e)));
  }, []);

  useEffect(refresh, [refresh]);

  if (error) return <div className="errorBanner">{error}</div>;
  if (!model) return <div className="placeholder">Loading the keymap</div>;

  const run = (p: Preset, direction: "apply" | "restore") => {
    setBusy(p.id);
    setNote(null);
    setError(null);
    const keyEdits = p.keyEdits.map((e) => ({
      layerId: e.layerId,
      index: e.index,
      newText: direction === "apply" ? e.after : e.factory,
    }));
    const encoderEdits = p.encoderEdits.map((e) => ({
      label: e.label,
      cw: direction === "apply" ? e.afterCw : e.factoryCw,
      ccw: direction === "apply" ? e.afterCcw : e.factoryCcw,
    }));
    applyEdits(keyEdits, encoderEdits, model.fileSha256)
      .then((m) => {
        setModel(m);
        setNote(
          direction === "apply"
            ? `${p.title} applied. Review the diff in Git, then build and flash the left half to feel it.`
            : `${p.title} restored to factory.`,
        );
      })
      .catch((e) => setError(String(e)))
      .finally(() => setBusy(null));
  };

  const groups: Array<Preset["group"]> = ["Keys", "Encoders"];

  return (
    <div className="gitView tweaksView">
      <div className="gitHead">
        <h2 className="viewTitle">Tweaks</h2>
        <button className="pickerClose" onClick={refresh}>
          Refresh
        </button>
        <span className="dim">
          Every apply is a file edit you can see in Git and revert here or there.
        </span>
      </div>

      {note && <div className="noteBanner">{note}</div>}

      {groups.map((g) => (
        <div key={g}>
          <p className="groupTitle">{g}</p>
          <div className="tweakGrid">
            {PRESETS.filter((p) => p.group === g).map((p) => {
              const state = presetState(p, model);
              const rows = presetRows(p, model);
              return (
                <div key={p.id} className="card tweakCard">
                  <div className="tweakHead">
                    <h3>{p.title}</h3>
                    <span className={`stateTag ${state === "applied" ? "new" : state === "custom" ? "deleted" : "modified"}`}>
                      {STATE_LABEL[state]}
                    </span>
                  </div>
                  <p>{p.effect}</p>
                  {p.tradeoff && <p className="dim">{p.tradeoff}</p>}
                  <details>
                    <summary>
                      {rows.length} change{rows.length > 1 ? "s" : ""}
                    </summary>
                    <div className="tweakRows">
                      {rows.map((r, i) => (
                        <div key={i} className="tweakRow">
                          <span className="tweakWhere">{r.where}</span>
                          <span className="mono">{r.current}</span>
                          <span className="tweakArrow">to</span>
                          <span className="mono">{r.after}</span>
                        </div>
                      ))}
                    </div>
                  </details>
                  <div className="tweakActions">
                    <button
                      className="applyBtn"
                      disabled={busy !== null || state === "applied"}
                      onClick={() => run(p, "apply")}
                    >
                      {busy === p.id ? "Writing" : "Apply"}
                    </button>
                    <button
                      className="pushBtn"
                      disabled={busy !== null || state === "factory"}
                      onClick={() => run(p, "restore")}
                    >
                      Restore factory
                    </button>
                  </div>
                </div>
              );
            })}
          </div>
        </div>
      ))}
    </div>
  );
}
