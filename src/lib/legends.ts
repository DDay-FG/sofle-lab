import type { KeyBinding, Layer } from "./ipc";

const KEYCODES: Record<string, string> = {
  ESC: "Esc", TAB: "Tab", BSPC: "Bspc", DEL: "Del", RET: "Enter", SPACE: "Space",
  LSHFT: "Shift", RSHFT: "Shift", LCTRL: "Ctrl", RCTRL: "Ctrl",
  LALT: "Alt", RALT: "Alt", LGUI: "Cmd", RGUI: "Cmd",
  N1: "1", N2: "2", N3: "3", N4: "4", N5: "5", N6: "6", N7: "7", N8: "8", N9: "9", N0: "0",
  SEMI: ";", SQT: "'", GRAVE: "`", TILDE: "~", COMMA: ",", DOT: ".", FSLH: "/", BSLH: "\\",
  PIPE: "|", LBRC: "{", RBRC: "}", LBKT: "[", RBKT: "]", LPAR: "(", RPAR: ")",
  UP: "↑", DOWN: "↓", LEFT: "←", RIGHT: "→",
  PG_UP: "PgUp", PG_DN: "PgDn", PRCNT: "%",
  KP_PLUS: "+", KP_MINUS: "-", KP_MULTIPLY: "*", KP_SLASH: "/", KP_DOT: ".", KP_EQUAL: "=",
  C_MUTE: "Mute", C_PLAY: "Play", C_VOL_UP: "Vol +", C_VOL_DN: "Vol -",
  K_UNDO: "Undo", K_CUT: "Cut", K_COPY: "Copy", K_PASTE: "Paste",
};

const MODS: Record<string, string> = {
  LS: "Shift", LC: "Ctrl", LA: "Opt", LG: "Cmd",
  RS: "Shift", RC: "Ctrl", RA: "AltGr", RG: "Cmd",
};

const RGBFX: Record<string, string> = {
  TOGGLE: "RGB on/off", NEXT: "RGB next", PREVIOUS: "RGB prev",
  HUE_UP: "Hue +", HUE_DOWN: "Hue -", BRIGHTEN: "Bri +", DIM: "Bri -",
  SPD_UP: "Spd +", SPD_DOWN: "Spd -", SELECT: "RGB pick",
};

export const KEYCODE_OPTIONS: string[] = [
  ...Object.keys(KEYCODES),
  ...Array.from({ length: 26 }, (_, i) => String.fromCharCode(65 + i)),
  ...Array.from({ length: 12 }, (_, i) => `F${i + 1}`),
  "HOME", "END", "INS", "CAPS", "PSCRN", "C_NEXT", "C_PREV", "C_PP",
].sort();

export interface KeycodeChoice {
  code: string;
  label: string;
}

/// One vocabulary everywhere: the picker rows carry the exact label the
/// board's keycaps render for that code.
export const KEYCODE_CHOICES: KeycodeChoice[] = KEYCODE_OPTIONS.map((code) => ({
  code,
  label: keycodeLegend(code),
}));

export function filterKeycodes(query: string, limit = 12): KeycodeChoice[] {
  const q = query.trim().toLowerCase();
  if (!q) return KEYCODE_CHOICES.slice(0, limit);
  const starts = (s: string) => s.toLowerCase().startsWith(q);
  const contains = (s: string) => s.toLowerCase().includes(q);
  const ranked = [
    ...KEYCODE_CHOICES.filter((c) => starts(c.label)),
    ...KEYCODE_CHOICES.filter((c) => !starts(c.label) && starts(c.code)),
    ...KEYCODE_CHOICES.filter(
      (c) => !starts(c.label) && !starts(c.code) && (contains(c.label) || contains(c.code)),
    ),
  ];
  return ranked.slice(0, limit);
}

/// The code a picker query means: exact code first, then exact label
/// (first match wins; LSHFT sorts before RSHFT), then a raw-code shape
/// like LS(A) passed through verbatim.
export function resolveKeycodeQuery(query: string): string | null {
  const q = query.trim();
  if (!q) return null;
  const byCode = KEYCODE_CHOICES.find((c) => c.code.toLowerCase() === q.toLowerCase());
  if (byCode) return byCode.code;
  const byLabel = KEYCODE_CHOICES.find((c) => c.label.toLowerCase() === q.toLowerCase());
  if (byLabel) return byLabel.code;
  if (/^[A-Za-z0-9_]+(\([A-Za-z0-9_()]+\))?$/.test(q)) return q.toUpperCase();
  return null;
}

export function keycodeLegend(code: string): string {
  if (KEYCODES[code]) return KEYCODES[code];
  if (/^F\d{1,2}$/.test(code)) return code;
  if (/^[A-Z]$/.test(code)) return code;
  const m = code.match(/^(LS|LC|LA|LG|RS|RC|RA|RG)\((.+)\)$/);
  if (m) return `${MODS[m[1]]} ${keycodeLegend(m[2])}`;
  return code;
}

export function legendFor(b: KeyBinding, layers: Layer[]): string {
  const p0 = b.params[0] ?? "";
  switch (b.behavior) {
    case "kp":
      return keycodeLegend(p0);
    case "trans":
      return "▽";
    case "none":
      return "";
    case "mo":
    case "tog":
    case "to": {
      const layer = layers.find((l) => l.id === Number(p0));
      return layer ? layer.displayName : `L${p0}`;
    }
    case "bt":
      if (p0 === "BT_CLR") return "BT clear";
      if (p0 === "BT_SEL") return `BT ${Number(b.params[1] ?? 0) + 1}`;
      return p0;
    case "rgbfx": {
      const m = p0.match(/^RGBFX_([A-Z_]+)\(/);
      return m && RGBFX[m[1]] ? RGBFX[m[1]] : "RGB";
    }
    case "mmv":
      return { MOVE_UP: "M ↑", MOVE_DOWN: "M ↓", MOVE_LEFT: "M ←", MOVE_RIGHT: "M →" }[p0] ?? "Mouse";
    case "msc":
      return { SCRL_UP: "Scr ↑", SCRL_DOWN: "Scr ↓" }[p0] ?? "Scroll";
    case "mkp":
      return { LCLK: "L click", MCLK: "M click", RCLK: "R click" }[p0] ?? "Click";
    case "mwheel":
      return ["Whl ↑", "Whl ↓", "Whl ←", "Whl →"][Number(p0)] ?? "Wheel";
    case "mt":
    case "hm": {
      const glyphs: Record<string, string> = {
        LCTRL: "⌃", RCTRL: "⌃", LALT: "⌥", RALT: "⌥",
        LGUI: "⌘", RGUI: "⌘", LSHFT: "⇧", RSHFT: "⇧",
      };
      const key = keycodeLegend(b.params[1] ?? "");
      return glyphs[p0] ? `${key} ${glyphs[p0]}` : `${key} +${p0}`;
    }
    case "sl": {
      const layer = layers.find((l) => l.id === Number(p0));
      return `${layer ? layer.displayName : `L${p0}`} 1x`;
    }
    case "caps_word":
      return "Caps Word";
    case "dmac":
      return `Macro ${p0}`;
    case "oledanim":
      return "OLED";
    case "studio_unlock":
      return "Studio";
    default:
      return b.behavior;
  }
}
