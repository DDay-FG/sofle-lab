import { useMemo, useState } from "react";
import type { KeyBinding, Layer } from "../lib/ipc";
import { filterKeycodes, keycodeLegend, resolveKeycodeQuery } from "../lib/legends";

type Mode = "kp" | "trans" | "none" | "mo" | "raw";

interface Props {
  binding: KeyBinding;
  layer: Layer;
  layers: Layer[];
  onApply: (text: string) => void;
  onClose: () => void;
  busy: boolean;
}

function inferMode(b: KeyBinding): Mode {
  if (b.behavior === "kp") return "kp";
  if (b.behavior === "trans") return "trans";
  if (b.behavior === "none") return "none";
  if (b.behavior === "mo") return "mo";
  return "raw";
}

export default function BehaviorPicker({ binding, layer, layers, onApply, onClose, busy }: Props) {
  const [mode, setMode] = useState<Mode>(inferMode(binding));
  const [query, setQuery] = useState(
    binding.behavior === "kp" ? keycodeLegend(binding.params[0] ?? "") : "",
  );
  const [open, setOpen] = useState(false);
  const [highlight, setHighlight] = useState(0);
  const [layerTarget, setLayerTarget] = useState(
    binding.behavior === "mo"
      ? Number(binding.params[0] ?? 1)
      : layers.find((l) => l.id !== layer.id)?.id ?? 1,
  );
  const [raw, setRaw] = useState(binding.text);

  const matches = useMemo(() => filterKeycodes(query), [query]);
  const resolvedCode = useMemo(() => resolveKeycodeQuery(query), [query]);

  const text = useMemo(() => {
    switch (mode) {
      case "kp":
        return resolvedCode ? `&kp ${resolvedCode}` : "";
      case "trans":
        return "&trans";
      case "none":
        return "&none";
      case "mo":
        return `&mo ${layerTarget}`;
      case "raw":
        return raw.trim();
    }
  }, [mode, resolvedCode, layerTarget, raw]);

  const pick = (code: string) => {
    setQuery(keycodeLegend(code));
    setOpen(false);
  };

  const MODES: Array<{ id: Mode; label: string }> = [
    { id: "kp", label: "Key" },
    { id: "trans", label: "Transparent" },
    { id: "none", label: "None" },
    { id: "mo", label: "Layer hold" },
    { id: "raw", label: "Raw" },
  ];

  return (
    <div className="picker">
      <div className="pickerHead">
        <span>
          Key {binding.index} on {layer.displayName}
        </span>
        <button className="pickerClose" onClick={onClose}>
          Close
        </button>
      </div>
      <div className="pickerModes">
        {MODES.map((m) => (
          <button
            key={m.id}
            className={mode === m.id ? "modeBtn active" : "modeBtn"}
            onClick={() => setMode(m.id)}
          >
            {m.label}
          </button>
        ))}
      </div>

      {mode === "kp" && (
        <div className="pickerRow combo">
          <span>Key</span>
          <div className="comboWrap">
            <input
              value={query}
              placeholder="Type the key name shown on the board"
              spellCheck={false}
              onChange={(e) => {
                setQuery(e.target.value);
                setOpen(true);
                setHighlight(0);
              }}
              onFocus={() => setOpen(true)}
              onBlur={() => setTimeout(() => setOpen(false), 120)}
              onKeyDown={(e) => {
                if (e.key === "ArrowDown") {
                  e.preventDefault();
                  setOpen(true);
                  setHighlight((h) => Math.min(h + 1, matches.length - 1));
                } else if (e.key === "ArrowUp") {
                  e.preventDefault();
                  setHighlight((h) => Math.max(h - 1, 0));
                } else if (e.key === "Enter") {
                  e.preventDefault();
                  if (open && matches[highlight]) pick(matches[highlight].code);
                } else if (e.key === "Escape") {
                  setOpen(false);
                }
              }}
            />
            {open && matches.length > 0 && (
              <div className="comboList" role="listbox">
                {matches.map((c, i) => (
                  <button
                    key={c.code}
                    type="button"
                    role="option"
                    aria-selected={i === highlight}
                    className={i === highlight ? "comboRow hi" : "comboRow"}
                    onMouseDown={(e) => {
                      e.preventDefault();
                      pick(c.code);
                    }}
                    onMouseEnter={() => setHighlight(i)}
                  >
                    <span className="comboLabel">{c.label}</span>
                    <span className="comboCode">{c.code}</span>
                  </button>
                ))}
              </div>
            )}
          </div>
        </div>
      )}

      {mode === "mo" && (
        <label className="pickerRow">
          Layer
          <select value={layerTarget} onChange={(e) => setLayerTarget(Number(e.target.value))}>
            {layers
              .filter((l) => l.id !== layer.id)
              .map((l) => (
                <option key={l.id} value={l.id}>
                  {l.displayName}
                </option>
              ))}
          </select>
        </label>
      )}
      {mode === "raw" && (
        <label className="pickerRow">
          Binding text
          <input value={raw} onChange={(e) => setRaw(e.target.value)} spellCheck={false} />
        </label>
      )}

      <div className="pickerApplyRow">
        <span className="mono">{text || "(incomplete)"}</span>
        <span className="dim">was {binding.text}</span>
        <button
          className="applyBtn"
          disabled={!text || text === binding.text || busy}
          onClick={() => onApply(text)}
        >
          {busy ? "Saving" : "Apply to file"}
        </button>
      </div>
    </div>
  );
}
