// The tweak catalog. Every preset is plain data over the generic
// applyEdits command; adding a new tweak is adding an entry here.
// Key indexes are CODE-order positions (rows of 12, 12, 12, 14, 10).

import type { KeymapModel } from "./ipc";

export interface PresetKeyEdit {
  layerId: number;
  index: number;
  after: string;
  factory: string;
}

export interface PresetEncoderEdit {
  label: string;
  afterCw: string;
  afterCcw: string;
  factoryCw: string;
  factoryCcw: string;
}

export interface Preset {
  id: string;
  group: "Keys" | "Encoders";
  title: string;
  effect: string;
  tradeoff?: string;
  keyEdits: PresetKeyEdit[];
  encoderEdits: PresetEncoderEdit[];
}

export type PresetState = "applied" | "factory" | "custom";

// &hm is the tuned hold-tap declared in the keymap (balanced flavor,
// require-prior-idle); it needs that behavior node to exist.
const HOME_ROW: Array<[number, string, string]> = [
  [25, "&hm LCTRL A", "&kp A"],
  [26, "&hm LALT S", "&kp S"],
  [27, "&hm LGUI D", "&kp D"],
  [28, "&hm LSHFT F", "&kp F"],
  [31, "&hm RSHFT J", "&kp J"],
  [32, "&hm RGUI K", "&kp K"],
  [33, "&hm RALT L", "&kp L"],
  [34, "&hm RCTRL SEMI", "&kp SEMI"],
];

export const PRESETS: Preset[] = [
  {
    id: "homeRowMods",
    group: "Keys",
    title: "Home row mods",
    effect:
      "A S D F and J K L ; stay themselves on tap and become Ctrl Opt Cmd Shift (mirrored) on hold. Shortcuts without pinky stretches.",
    tradeoff:
      "Fast rolls can misfire as holds while you adapt; give it a few days before judging.",
    keyEdits: HOME_ROW.map(([index, after, factory]) => ({ layerId: 0, index, after, factory })),
    encoderEdits: [],
  },
  {
    id: "spaceCadet",
    group: "Keys",
    title: "Space Cadet shift",
    effect: "Both Shift keys type ( or ) on tap and stay Shift on hold.",
    keyEdits: [
      { layerId: 0, index: 24, after: "&mt LSHFT LPAR", factory: "&kp LSHFT" },
      { layerId: 0, index: 49, after: "&mt RSHFT RPAR", factory: "&kp RSHFT" },
    ],
    encoderEdits: [],
  },
  {
    id: "capsWord",
    group: "Keys",
    title: "Caps Word on Raise + G",
    effect:
      "Tap it, type a constant LIKE_THIS, and caps turn off at space or punctuation.",
    keyEdits: [{ layerId: 2, index: 29, after: "&caps_word", factory: "&trans" }],
    encoderEdits: [],
  },
  {
    id: "oneShotRaise",
    group: "Keys",
    title: "One-shot Raise on Lower + X",
    effect:
      "Lower then X arms Raise for exactly one keypress: a single number, bracket, or click without holding the layer.",
    keyEdits: [{ layerId: 1, index: 38, after: "&sl 2", factory: "&trans" }],
    encoderEdits: [],
  },
  {
    id: "tabWheel",
    group: "Encoders",
    title: "Tab wheel (right encoder, CODE)",
    effect: "Turn the right knob to walk browser and IDE tabs: Ctrl+Tab and Ctrl+Shift+Tab.",
    tradeoff: "Replaces the mouse-wheel scroll the right knob does today.",
    keyEdits: [],
    encoderEdits: [
      {
        label: "enc_r0",
        afterCw: "&kp LC(TAB)",
        afterCcw: "&kp LC(LS(TAB))",
        factoryCw: "&mwheel 0",
        factoryCcw: "&mwheel 1",
      },
    ],
  },
  {
    id: "pageScroll",
    group: "Encoders",
    title: "Page scroll (left encoder, CODE)",
    effect: "Turn the left knob for Page Up and Page Down.",
    tradeoff: "Replaces volume on the left knob; volume stays reachable in menus.",
    keyEdits: [],
    encoderEdits: [
      {
        label: "enc_l0",
        afterCw: "&kp PG_UP",
        afterCcw: "&kp PG_DN",
        factoryCw: "&kp C_VOL_UP",
        factoryCcw: "&kp C_VOL_DN",
      },
    ],
  },
  {
    id: "undoWheel",
    group: "Encoders",
    title: "Undo wheel (left encoder, Lower)",
    effect: "Hold Lower and turn the left knob: counter-clockwise undoes (Cmd+Z), clockwise redoes (Cmd+Shift+Z).",
    tradeoff: "Replaces RGB mode cycling on that knob; RGB keys on Lower still cover it.",
    keyEdits: [],
    encoderEdits: [
      {
        label: "enc_l1",
        afterCw: "&kp LG(LS(Z))",
        afterCcw: "&kp LG(Z)",
        factoryCw: "&rgbfx RGBFX_NEXT(0)",
        factoryCcw: "&rgbfx RGBFX_PREVIOUS(0)",
      },
    ],
  },
  {
    id: "zoomWheel",
    group: "Encoders",
    title: "Zoom wheel (right encoder, Raise)",
    effect: "Hold Raise and turn the right knob to zoom: Cmd+= in, Cmd+- out.",
    tradeoff: "Replaces RGB speed on that knob.",
    keyEdits: [],
    encoderEdits: [
      {
        label: "enc_r2",
        afterCw: "&kp LG(EQUAL)",
        afterCcw: "&kp LG(MINUS)",
        factoryCw: "&rgbfx RGBFX_SPD_UP(0)",
        factoryCcw: "&rgbfx RGBFX_SPD_DOWN(0)",
      },
    ],
  },
];

export interface PresetTargetRow {
  where: string;
  current: string;
  after: string;
}

export function presetState(p: Preset, model: KeymapModel): PresetState {
  const currents: Array<{ current: string; after: string; factory: string }> = [];
  for (const e of p.keyEdits) {
    const layer = model.layers.find((l) => l.id === e.layerId);
    const b = layer?.bindings.find((x) => x.index === e.index);
    currents.push({ current: b?.text ?? "", after: e.after, factory: e.factory });
  }
  for (const e of p.encoderEdits) {
    const enc = model.encoders.find((x) => x.label === e.label);
    currents.push({ current: enc?.cw ?? "", after: e.afterCw, factory: e.factoryCw });
    currents.push({ current: enc?.ccw ?? "", after: e.afterCcw, factory: e.factoryCcw });
  }
  if (currents.every((c) => c.current === c.after)) return "applied";
  if (currents.every((c) => c.current === c.factory)) return "factory";
  return "custom";
}

export function presetRows(p: Preset, model: KeymapModel): PresetTargetRow[] {
  const rows: PresetTargetRow[] = [];
  for (const e of p.keyEdits) {
    const layer = model.layers.find((l) => l.id === e.layerId);
    const b = layer?.bindings.find((x) => x.index === e.index);
    rows.push({
      where: `${layer?.displayName ?? e.layerId} · key ${e.index}`,
      current: b?.text ?? "?",
      after: e.after,
    });
  }
  for (const e of p.encoderEdits) {
    const enc = model.encoders.find((x) => x.label === e.label);
    rows.push({
      where: `${e.label} cw`,
      current: enc?.cw ?? "?",
      after: e.afterCw,
    });
    rows.push({
      where: `${e.label} ccw`,
      current: enc?.ccw ?? "?",
      after: e.afterCcw,
    });
  }
  return rows;
}
