import type { Pt } from "../geometry/pt";

/** Steps of distance per world unit the nearest-pair order tells apart. */
const DISTANCE_STEPS = 1024;

/** How many of its nearest free points each system keeps to hand while the pairs are taken. */
const CANDIDATES = 24;

/**
 * For each of `from`, the index of the point of `to` it takes: the nearest pair of all goes
 * first, then the nearest of what is left, until every one of `from` has a point. Pairs are
 * ordered by their distance to a thousandth of a unit, then by the point's place and the
 * system's.
 *
 * Rather than sort every pair, each system keeps its `CANDIDATES` nearest points, and a heap
 * holds each system's nearest that is still free. A system whose kept points are all taken
 * finds its nearest free ones again, so the pairs come off in the same order a full sort gives.
 */
export function nearestFree(from: readonly Pt[], to: readonly Pt[]): number[] {
  const m = to.length;
  const taken = new Uint8Array(m);
  const pointOf = new Array<number>(from.length).fill(-1);
  /** Each pair's key: its distance in steps, then its point, packed so plain numbers order them. */
  const keyOf = (i: number, j: number) =>
    Math.round(Math.hypot(from[i].x - to[j].x, from[i].y - to[j].y) * DISTANCE_STEPS) * m + j;
  const kept: Float64Array[] = [];
  const next = new Int32Array(from.length);
  /** The nearest free points of system `i`, as sorted keys. */
  const refill = (i: number) => {
    const best = new Float64Array(CANDIDATES);
    let count = 0;
    for (let j = 0; j < m; j++) {
      if (taken[j] === 1) continue;
      const key = keyOf(i, j);
      if (count === CANDIDATES && key >= best[count - 1]) continue;
      let at = count < CANDIDATES ? count++ : count - 1;
      while (at > 0 && best[at - 1] > key) {
        best[at] = best[at - 1];
        at--;
      }
      best[at] = key;
    }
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
