import type { Pt } from "../geometry/pt";

/** Steps of distance per world unit the nearest-pair order tells apart. */
const DISTANCE_STEPS = 1024;

/** How many of its nearest free points each system keeps to hand while the pairs are taken. */
const CANDIDATES = 8;

/** About how many points one cell of the grid they are found in holds. */
const CELL_POINTS = 2;

/**
 * For each of `from`, the index of the point of `to` it takes: the nearest pair of all goes
 * first, then the nearest of what is left, until every one of `from` has a point. Pairs are
 * ordered by their distance to a thousandth of a unit, then by the point's place and the
 * system's.
 *
 * Rather than sort every pair, each system keeps its `CANDIDATES` nearest points, and a heap
 * holds each system's nearest that is still free. A system whose kept points are all taken
 * finds its nearest free ones again, so the pairs come off in the same order a full sort gives.
 * Points are looked for in rings of grid cells around the system, out to where none can be nearer.
 */
export function nearestFree(from: readonly Pt[], to: readonly Pt[]): number[] {
  const m = to.length;
  const taken = new Uint8Array(m);
  const pointOf = new Array<number>(from.length).fill(-1);
  /** Each pair's key: its distance in steps, then its point, packed so plain numbers order them. */
  const keyOf = (i: number, j: number) => {
    const dx = from[i].x - to[j].x;
    const dy = from[i].y - to[j].y;
    return Math.round(Math.sqrt(dx * dx + dy * dy) * DISTANCE_STEPS) * m + j;
  };
  const cells = new Cells(to);
  const kept: Float64Array[] = [];
  const next = new Int32Array(from.length);
  /** The nearest free points of system `i`, as sorted keys. */
  const refill = (i: number) => {
    const best = new Float64Array(CANDIDATES);
    let count = 0;
    cells.outward(
      from[i],
      (j) => {
        if (taken[j] === 1) return;
        const key = keyOf(i, j);
        if (count === CANDIDATES && key >= best[count - 1]) return;
        let at = count < CANDIDATES ? count++ : count - 1;
        while (at > 0 && best[at - 1] > key) {
          best[at] = best[at - 1];
          at--;
        }
        best[at] = key;
      },
      (beyond) => count === CANDIDATES && (beyond * DISTANCE_STEPS - 1) * m > best[count - 1],
    );
    kept[i] = best.subarray(0, count);
    next[i] = 0;
  };
  /** System `i`'s nearest free pair's key, finding its points again once those kept are taken; null with none free. */
  const nearest = (i: number): number | null => {
    for (;;) {
      const list = kept[i];
      while (next[i] < list.length && taken[list[next[i]] % m] === 1) next[i]++;
      if (next[i] < list.length) return list[next[i]];
      if (list.length < CANDIDATES) return null;
      refill(i);
    }
  };
  const heap = new MinHeap();
  for (let i = 0; i < from.length; i++) {
    refill(i);
    const key = nearest(i);
    if (key !== null) heap.push(key, i);
  }
  for (let top = heap.pop(); top !== null; top = heap.pop()) {
    const [key, i] = top;
    const j = key % m;
    if (taken[j] === 1) {
      const again = nearest(i);
      if (again !== null) heap.push(again, i);
      continue;
    }
    pointOf[i] = j;
    taken[j] = 1;
  }
  return pointOf;
}

/** Points in a grid of square cells, to be met from the nearest cells outward. */
export class Cells {
  private readonly x0: number;
  private readonly y0: number;
  private readonly side: number;
  private readonly across: number;
  private readonly down: number;
  /** The points of cell `c` are `order` from `starts[c]` up to `starts[c + 1]`. */
  private readonly starts: Int32Array;
  private readonly order: Int32Array;

  constructor(points: readonly Pt[]) {
    let [x0, y0, x1, y1] = [Infinity, Infinity, -Infinity, -Infinity];
    for (const { x, y } of points) {
      x0 = Math.min(x0, x);
      y0 = Math.min(y0, y);
      x1 = Math.max(x1, x);
      y1 = Math.max(y1, y);
    }
    this.x0 = x0;
    this.y0 = y0;
    const [w, h] = points.length > 0 ? [x1 - x0, y1 - y0] : [0, 0];
    const wanted = Math.max(1, points.length / CELL_POINTS);
    // Never more than `wanted` cells along a side, however thin the box is.
    this.side = Math.max(Math.sqrt((w * h) / wanted), Math.max(w, h) / wanted) || 1;
    this.across = Math.floor(w / this.side) + 1;
    this.down = Math.floor(h / this.side) + 1;
    this.starts = new Int32Array(this.across * this.down + 1);
    this.order = new Int32Array(points.length);
    const cellOf = points.map((p) => this.row(p.y) * this.across + this.column(p.x));
    for (const c of cellOf) this.starts[c + 1]++;
    for (let c = 0; c < this.across * this.down; c++) this.starts[c + 1] += this.starts[c];
    const next = this.starts.slice();
    cellOf.forEach((c, j) => (this.order[next[c]++] = j));
  }

  /**
   * Visits the points by rings of cells around `p`'s, or around the cell nearest it when it stands
   * outside them. After each ring, `done` is told how near an unvisited point could still be.
   */
  outward(p: Pt, visit: (j: number) => void, done: (beyond: number) => boolean): void {
    const cx = this.column(p.x);
    const cy = this.row(p.y);
    const last = Math.max(cx, this.across - 1 - cx, cy, this.down - 1 - cy);
    for (let ring = 0; ring <= last; ring++) {
      for (let y = Math.max(0, cy - ring); y <= Math.min(this.down - 1, cy + ring); y++) {
        const edge = y === cy - ring || y === cy + ring;
        const by = edge || ring === 0 ? 1 : 2 * ring;
        for (let x = cx - ring; x <= cx + ring; x += by) {
          if (x < 0 || x >= this.across) continue;
          const c = y * this.across + x;
          for (let k = this.starts[c]; k < this.starts[c + 1]; k++) visit(this.order[k]);
        }
      }
      if (done(this.beyond(p, cx, cy, ring))) return;
    }
  }

  /** The least distance from `p` to any cell more than `ring` cells from (`cx`, `cy`). */
  private beyond(p: Pt, cx: number, cy: number, ring: number): number {
    const left = p.x - (this.x0 + (cx - ring) * this.side);
    const right = this.x0 + (cx + ring + 1) * this.side - p.x;
    const top = p.y - (this.y0 + (cy - ring) * this.side);
    const bottom = this.y0 + (cy + ring + 1) * this.side - p.y;
    let least = Infinity;
    if (cx - ring > 0) least = Math.min(least, left);
    if (cx + ring < this.across - 1) least = Math.min(least, right);
    if (cy - ring > 0) least = Math.min(least, top);
    if (cy + ring < this.down - 1) least = Math.min(least, bottom);
    return Math.max(0, least);
  }

  private column(x: number): number {
    return Math.min(this.across - 1, Math.max(0, Math.floor((x - this.x0) / this.side)));
  }

  private row(y: number): number {
    return Math.min(this.down - 1, Math.max(0, Math.floor((y - this.y0) / this.side)));
  }
}

/** A binary heap of (key, system) entries, smallest key first and then smallest system. */
class MinHeap {
  private readonly keys: number[] = [];
  private readonly ids: number[] = [];

  push(key: number, id: number): void {
    const { keys, ids } = this;
    let at = keys.length;
    keys.push(key);
    ids.push(id);
    while (at > 0) {
      const up = (at - 1) >> 1;
      if (!this.before(at, up)) break;
      this.swap(at, up);
      at = up;
    }
  }

  pop(): [number, number] | null {
    const { keys, ids } = this;
    if (keys.length === 0) return null;
    const top: [number, number] = [keys[0], ids[0]];
    const lastKey = keys.pop()!;
    const lastId = ids.pop()!;
    if (keys.length > 0) {
      keys[0] = lastKey;
      ids[0] = lastId;
      let at = 0;
      for (;;) {
        const l = 2 * at + 1;
        const r = l + 1;
        let low = at;
        if (l < keys.length && this.before(l, low)) low = l;
        if (r < keys.length && this.before(r, low)) low = r;
        if (low === at) break;
        this.swap(at, low);
        at = low;
      }
    }
    return top;
  }

  private before(a: number, b: number): boolean {
    const { keys, ids } = this;
    return keys[a] < keys[b] || (keys[a] === keys[b] && ids[a] < ids[b]);
  }

  private swap(a: number, b: number): void {
    const { keys, ids } = this;
    [keys[a], keys[b]] = [keys[b], keys[a]];
    [ids[a], ids[b]] = [ids[b], ids[a]];
  }
}
