// Physical positions for the 60 binding slots, in binding order:
// rows of 12, 12, 12, 14 (with the two encoder pushes), 10 thumbs.
// Units are key sizes (1u); the SVG scales them.

export interface KeyPos {
  x: number;
  y: number;
  w: number;
  h: number;
  r: number;
  round?: boolean;
}

const HALF = 6;
const GAP = 2.2;
export const BOARD_W = HALF * 2 + GAP; // 14.2u
export const BOARD_H = 6.1;

// Column stagger offsets, left half outer (pinky) to inner.
const COL_OFF = [0.55, 0.4, 0.15, 0, 0.1, 0.25];

function leftKey(col: number, row: number): KeyPos {
  return { x: col, y: row + COL_OFF[col], w: 1, h: 1, r: 0 };
}

// c: 0 = inner (next to the gap) .. 5 = outer, matching binding order.
function rightKey(c: number, row: number): KeyPos {
  return { x: HALF + GAP + c, y: row + COL_OFF[5 - c], w: 1, h: 1, r: 0 };
}

function mirror(p: KeyPos): KeyPos {
  return { ...p, x: BOARD_W - p.x - 1, r: -p.r };
}

function buildPositions(): KeyPos[] {
  const out: KeyPos[] = [];
  for (let row = 0; row < 3; row++) {
    for (let col = 0; col < 6; col++) out.push(leftKey(col, row));
    for (let c = 0; c < 6; c++) out.push(rightKey(c, row));
  }
  // Row 3: six left, encoder pushes, six right.
  for (let col = 0; col < 6; col++) out.push(leftKey(col, 3));
  out.push({ x: HALF + 0.15, y: 3.55, w: 0.9, h: 0.9, r: 0, round: true }); // MUTE
  out.push({ x: HALF + GAP - 1.05, y: 3.55, w: 0.9, h: 0.9, r: 0, round: true }); // PLAY
  for (let c = 0; c < 6; c++) out.push(rightKey(c, 3));
  // Thumbs: left five (outer to inner), then right five (inner to outer).
  const leftThumbs: KeyPos[] = [
    { x: 2.0, y: 4.15, w: 1, h: 1, r: 0 },
    { x: 3.05, y: 4.15, w: 1, h: 1, r: 0 },
    { x: 4.1, y: 4.2, w: 1, h: 1, r: 8 },
    { x: 5.1, y: 4.4, w: 1, h: 1, r: 16 },
    { x: 6.05, y: 4.7, w: 1, h: 1, r: 24 },
  ];
  out.push(...leftThumbs);
  out.push(...[...leftThumbs].reverse().map(mirror));
  return out;
}

export const positions: KeyPos[] = buildPositions();
