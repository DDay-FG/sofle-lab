import { useEffect, useState } from "react";
import { loadKeymap, saveBinding, type KeymapModel } from "../lib/ipc";
import BoardSvg from "../components/BoardSvg";
import BehaviorPicker from "../components/BehaviorPicker";

export default function Board() {
  const [model, setModel] = useState<KeymapModel | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [layerId, setLayerId] = useState(0);
  const [selected, setSelected] = useState<number | null>(null);
  const [editError, setEditError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    loadKeymap()
      .then(setModel)
      .catch((e) => setError(String(e)));
  }, []);

  if (error) {
    return (
      <div className="errorBanner">
        <strong>Keymap load failed.</strong> {error}
      </div>
    );
  }
  if (!model) return <div className="placeholder">Loading the keymap</div>;

  const layer = model.layers.find((l) => l.id === layerId) ?? model.layers[0];
  const selectedBinding =
    selected !== null ? layer.bindings.find((b) => b.index === selected) : undefined;

  return (
    <div className="boardView">
      <div className="layerTabs">
        {model.layers.map((l) => (
          <button
            key={l.id}
            className={l.id === layer.id ? "layerTab active" : "layerTab"}
            onClick={() => {
              setLayerId(l.id);
              setSelected(null);
            }}
          >
            {l.displayName}
          </button>
        ))}
        <span className="fileTag">config/sofle.keymap · {model.fileSha256.slice(0, 8)}</span>
      </div>

      <BoardSvg layer={layer} layers={model.layers} selectedIndex={selected} onSelect={setSelected} />

      {editError && (
        <div className="errorBanner" style={{ marginTop: 10 }}>
          {editError}{" "}
          <button className="pickerClose" onClick={() => setEditError(null)}>
            Dismiss
          </button>
        </div>
      )}

      {selectedBinding && (
        <BehaviorPicker
          key={`${layer.id}:${selectedBinding.index}`}
          binding={selectedBinding}
          layer={layer}
          layers={model.layers}
          busy={busy}
          onClose={() => setSelected(null)}
          onApply={(text) => {
            setBusy(true);
            setEditError(null);
            saveBinding(layer.id, selectedBinding.index, text, model.fileSha256)
              .then((m) => {
                setModel(m);
                setSelected(null);
              })
              .catch((e) => setEditError(String(e)))
              .finally(() => setBusy(false));
          }}
        />
      )}

      <div className="hazardStrip">
        <span className="hazardTitle">Protected hardware blocks (read-only):</span>
        {model.hazards.map((h, i) => (
          <span key={i} className="hazardItem mono" title={`bytes ${h.start}-${h.end}`}>
            {h.excerpt}
          </span>
        ))}
      </div>
    </div>
  );
}
