import type { Pt } from "./pt";

/** The step the search for a seat moves by, in world units: finer than a player can see. */
const CELL = 1.5;
/** How far below the emblem's middle a name's room is taken, as a share of the square's side. */
const NAME_ROW = 0.375;
/** The emblem's side, as a share of the square's. */
const EMBLEM_SHARE = 0.6;
/** The game shows no emblem where the square is smaller: its `BORDER_MIN_SIZE_FOR_SYMBOL`. */
const EMBLEM_MIN_SIDE = 16;
/** How far below that row a name's line ends, in world units. */
const NAME_DROP = 1.6;
/** A name with fewer letters than this is written as narrow as if it had this many. */
const FULL_WIDTH_LETTERS = 10;

/**
 * Where the game seats an empire's emblem on one piece of its territory: the largest upright
 * square that fits in the piece, (`x`, `y`) its middle and `side` its side. Of squares as large,
 * the game takes the topmost, then the rightmost on screen. `reach` is how far a name on the
 * emblem's x can run to either side, `NAME_ROW` below the middle, before the nearer edge.
 */
export interface Seat {
  x: number;
  y: number;
  side: number;
  reach: number;
}

/**
 * An empire's label on its seat: the emblem's side, 0 where the game shows none, the name's width
 * and where its line ends.
 */
export interface SeatedLabel {
  emblem: number;
  width: number;
  bottom: number;
}

/**
 * The label of an empire whose name has `letters` letters, sized as the game sizes it: a name fills
 * the room on its row, so over a small emblem in a wide piece it is large enough to reach up
 * over the emblem. `minWidth` is `MAPNAME_BORDER_MIN_SIZE`, and a piece with less room than half
 * of it has a name that runs over its borders.
 */
export function labelOn({ y, side, reach }: Seat, letters: number, minWidth: number): SeatedLabel {
  const room = Math.max(2 * reach, minWidth / 2);
  return {
    emblem: side < EMBLEM_MIN_SIDE ? 0 : EMBLEM_SHARE * side,
    width: room * Math.min(1, letters / FULL_WIDTH_LETTERS),
    bottom: y + NAME_ROW * side + NAME_DROP,
  };
}

/** The seat of a piece, given as its outer ring and its holes; null for one with no room. */
export function seatOf(rings: readonly (readonly Pt[])[], cell = CELL): Seat | null {
  const outer = rings[0] ?? [];
  let x0 = Infinity;
  let y0 = Infinity;
  let x1 = -Infinity;
  let y1 = -Infinity;
  for (const p of outer) {
    x0 = Math.min(x0, p.x);
    y0 = Math.min(y0, p.y);
    x1 = Math.max(x1, p.x);
    y1 = Math.max(y1, p.y);
  }
  const cols = Math.ceil((x1 - x0) / cell);
  const rows = Math.ceil((y1 - y0) / cell);
  if (!(cols > 0 && rows > 0)) return null;
  const lines = crossings(rings, y0 + cell / 2, cell, rows);

  // `above[c + 1]` is the side, in cells, of the largest square whose bottom right cell is `c`.
  let above = new Uint16Array(cols + 1);
  let here = new Uint16Array(cols + 1);
  let best = 0;
  let right = 0;
  let bottom = 0;
  for (let r = 0; r < rows; r++) {
    here.fill(0);
    const line = lines[r];
    for (let k = 0; k + 1 < line.length; k += 2) {
      const first = Math.max(0, Math.ceil((line[k] - x0) / cell - 0.5));
      const last = Math.min(cols - 1, Math.floor((line[k + 1] - x0) / cell - 0.5));
      for (let c = first; c <= last; c++) {
        const side = 1 + Math.min(above[c], above[c + 1], here[c]);
        here[c + 1] = side;
        // Rows run down the screen and x runs to the left on it, so the first found is the one.
        if (side > best) {
          best = side;
          right = c + 1;
          bottom = r + 1;
        }
      }
    }
    [above, here] = [here, above];
  }
  if (best === 0) return null;
  const side = best * cell;
  const x = x0 + right * cell - side / 2;
  const y = y0 + bottom * cell - side / 2;
  return { x, y, side, reach: reachAt(crossings(rings, y + NAME_ROW * side, cell, 1)[0], x) };
}

/** Where each of `rows` lines, a `step` apart from `y0`, crosses the rings: `[left, right, left, right, …]`. */
function crossings(
  rings: readonly (readonly Pt[])[],
  y0: number,
  step: number,
  rows: number,
): number[][] {
  const lines: number[][] = Array.from({ length: rows }, () => []);
  for (const ring of rings) {
    for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) {
      const a = ring[j];
      const b = ring[i];
      const first = Math.max(0, Math.ceil((Math.min(a.y, b.y) - y0) / step));
      const last = Math.min(rows - 1, Math.floor((Math.max(a.y, b.y) - y0) / step));
      for (let r = first; r <= last; r++) {
        const y = y0 + r * step;
        if (a.y > y !== b.y > y) lines[r].push(a.x + ((y - a.y) / (b.y - a.y)) * (b.x - a.x));
      }
    }
  }
  for (const line of lines) line.sort((p, q) => p - q);
  return lines;
}

/** How far `x` lies from the nearer end of the stretch it is in; 0 outside every stretch. */
function reachAt(line: readonly number[], x: number): number {
  for (let k = 0; k + 1 < line.length; k += 2) {
    if (line[k] <= x && x <= line[k + 1]) return Math.min(x - line[k], line[k + 1] - x);
  }
  return 0;
}
