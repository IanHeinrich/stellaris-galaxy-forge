import { LANE_TOUCH, onInside } from "../geometry/laneTouch";
import type { Pt } from "../geometry/pt";
import type { Segment } from "../geometry/segments";

/** Which of `points` each system should take, and what the choice is weighed on. */
export interface SeatProblem {
  /** The shape's points, as many as there are systems. */
  points: readonly Pt[];
  /** Where each system would stand with the selection laid over the shape. */
  wants: readonly Pt[];
  /** Lanes between two of the systems, by index. */
  inner: ReadonlyArray<readonly [number, number]>;
  /** Lanes from a system out to one that stays where it is. */
  outer: ReadonlyArray<readonly [number, Pt]>;
  /** Systems of one empire that stand side by side in its territory, by index. */
  territory: ReadonlyArray<readonly [number, number]>;
  /** Whether the inner lanes stay once arranged; when not, they only say who belongs together. */
  innerStays: boolean;
  /** The lanes and systems the arrange leaves where they are. */
  fixedLanes: readonly Segment[];
  fixedSystems: readonly Pt[];
}

/** What a system pays for each unit it stands from where it would, beside 1 for a unit of lane in a territory. */
const DRIFT = 0.15;

/**
 * What two neighbours in a territory pay for each unit they stand further apart than
 * `TOGETHER_STEPS` steps between neighbouring points, about where their borders come apart. It is
 * shared among the neighbours of whichever has fewer: a small empire or the tip of a border holds
 * on tightly, and the many pairs deep inside a large empire don't outweigh its lanes.
 */
const APART = 8;
const TOGETHER_STEPS = 1.3;

/** What each unit of a lane costs outside a territory, beside 1 for a lane within one. */
const LOOSE = 0.6;

/** What one conflict costs, in steps between neighbouring points. */
const CONFLICT_STEPS = 3;

/** Not worked out yet, in a table of conflicts. */
const UNKNOWN = -1;

/**
 * Systems in their seats, with what they cost there: their lanes' length, how far each system
 * stands from where it would and from its neighbours in a territory, and `CONFLICT_STEPS` steps
 * for each conflict. A conflict is a pair of lanes that cross or lie along each other, or a lane
 * that passes through a system. A lane outside a territory counts for `LOOSE` of its length.
 *
 * The seats never move, so what a lane between two seats runs into among the things that stay
 * is worked out once per pair of seats. Lanes that move are checked against each other.
 */
export class SeatTable {
  readonly n: number;
  /** The seat of each system, and the system in each seat. */
  readonly seatOf: Int32Array;
  readonly systemIn: Int32Array;
  /** The lanes of each system, and the systems each is joined to. */
  readonly lanesOf: number[][];
  readonly joined: number[][];
  /** The neighbours of each system in its territory. */
  private readonly beside: number[][];
  /** What system `i` pays for each unit of gap to each of those. */
  private readonly hold: number[][];
  /** How far apart two of those stand at no cost, in world units. */
  private readonly together: number;
  /** The average distance from a point to its nearest neighbour. */
  readonly step: number;
  /** What one conflict costs, in world units. */
  readonly penalty: number;
  /** Lane pairs checked so far: a measure of work that is the same on every machine. */
  work = 0;

  private readonly px: Float64Array;
  private readonly py: Float64Array;
  /** What each unit of each lane's length costs. */
  private readonly pull: Float64Array;
  private readonly lanes: number;
  private readonly inner: number;
  /** Lanes from here on are counted for conflicts: all of them, or only the outer ones. */
  private readonly counted: number;
  private readonly from: Int32Array;
  private readonly to: Int32Array;
  private readonly ax: Float64Array;
  private readonly ay: Float64Array;
  private readonly bx: Float64Array;
  private readonly by: Float64Array;
  /** Each lane's conflicts with the other moving lanes, and with what stays. */
  private readonly moving: Int32Array;
  private readonly still: Int32Array;
  private readonly stillInner: Int16Array;
  private readonly stillOuter: Int16Array;
  private readonly fixedLanes: readonly Segment[];
  private readonly fixedSystems: readonly Pt[];
  private readonly touched: Uint8Array;

  constructor(
    readonly problem: SeatProblem,
    seats: ArrayLike<number>,
    readonly near: readonly Int32Array[],
    step: number,
    shared?: SeatTable,
  ) {
    const { points, inner, outer } = problem;
    const n = (this.n = points.length);
    this.step = step;
    this.penalty = CONFLICT_STEPS * step;
    this.together = TOGETHER_STEPS * step;
    this.px = Float64Array.from(points, (p) => p.x);
    this.py = Float64Array.from(points, (p) => p.y);
    this.seatOf = Int32Array.from(seats);
    this.systemIn = new Int32Array(n);
    this.seatOf.forEach((seat, i) => (this.systemIn[seat] = i));
    const m = (this.lanes = inner.length + outer.length);
    this.inner = inner.length;
    this.counted = problem.innerStays ? 0 : inner.length;
    this.from = new Int32Array(m);
    this.to = new Int32Array(m).fill(-1);
    this.pull = new Float64Array(m).fill(LOOSE);
    const within = new Set(problem.territory.map(([a, b]) => Math.min(a, b) * n + Math.max(a, b)));
    inner.forEach(([a, b], e) => {
      if (within.has(Math.min(a, b) * n + Math.max(a, b))) this.pull[e] = 1;
    });
    this.ax = new Float64Array(m);
    this.ay = new Float64Array(m);
    this.bx = new Float64Array(m);
    this.by = new Float64Array(m);
    this.moving = new Int32Array(m);
    this.still = new Int32Array(m);
    this.touched = new Uint8Array(m);
    this.lanesOf = Array.from({ length: n }, () => []);
    this.joined = Array.from({ length: n }, () => []);
    inner.forEach(([a, b], e) => {
      this.from[e] = a;
      this.to[e] = b;
      this.lanesOf[a].push(e);
      this.lanesOf[b].push(e);
      this.joined[a].push(b);
      this.joined[b].push(a);
    });
    this.beside = Array.from({ length: n }, () => []);
    for (const [a, b] of problem.territory) {
      this.beside[a].push(b);
      this.beside[b].push(a);
    }
    this.hold = this.beside.map((list) =>
      list.map((j) => APART / Math.min(list.length, this.beside[j].length)),
    );
    outer.forEach(([a, end], k) => {
      const e = inner.length + k;
      this.from[e] = a;
      this.bx[e] = end.x;
      this.by[e] = end.y;
      this.lanesOf[a].push(e);
    });
    this.stillInner = shared?.stillInner ?? new Int16Array(n * n).fill(UNKNOWN);
    this.stillOuter = shared?.stillOuter ?? new Int16Array(outer.length * n).fill(UNKNOWN);
    this.fixedLanes = shared?.fixedLanes ?? withinReach(problem);
    this.fixedSystems = problem.fixedSystems;
    for (let e = 0; e < m; e++) this.lay(e);
  }

  /** Works out every lane's conflicts; needed once before `conflicts`, `total` or `trySwap`. */
  countAll(): this {
    this.moving.fill(0);
    for (let e = this.counted; e < this.lanes; e++) {
      this.still[e] = this.stillOf(e);
      for (let f = e + 1; f < this.lanes; f++) {
        if (!this.clash(e, f)) continue;
        this.moving[e]++;
        this.moving[f]++;
      }
      this.work += this.lanes - e;
    }
    return this;
  }

  /** Every conflict, each once. */
  conflicts(): number {
    let twice = 0;
    let still = 0;
    for (let e = this.counted; e < this.lanes; e++) {
      twice += this.moving[e];
      still += this.still[e];
    }
    return twice / 2 + still;
  }

  /** How many things the lanes of system `i` run into. */
  conflictsOf(i: number): number {
    let sum = 0;
    for (const e of this.lanesOf[i]) sum += this.moving[e] + this.still[e];
    return sum;
  }

  /** The lanes' length, the systems' drift and what territories pay for gaps, in world units. */
  length(): number {
    let sum = 0;
    for (let e = 0; e < this.lanes; e++) sum += this.laneLength(e);
    for (let i = 0; i < this.n; i++) sum += this.drift(i, this.seatOf[i]);
    for (let i = 0; i < this.n; i++) sum += this.gaps(i, this.seatOf[i], -1) / 2;
    return sum;
  }

  /** What the whole seating costs, in world units. */
  total(): number {
    return this.length() + this.penalty * this.conflicts();
  }

  /** How much `length` grows when systems `i` and `j` trade seats. */
  lengthChange(i: number, j: number): number {
    const [si, sj] = [this.seatOf[i], this.seatOf[j]];
    let change = this.drift(i, sj) + this.drift(j, si) - this.drift(i, si) - this.drift(j, sj);
    change += this.reach(i, sj, j) - this.reach(i, si, j);
    change += this.reach(j, si, i) - this.reach(j, sj, i);
    change += this.gaps(i, sj, j) - this.gaps(i, si, j);
    change += this.gaps(j, si, i) - this.gaps(j, sj, i);
    return change;
  }

  /** Trades the seats of `i` and `j`, leaving the conflicts as they were counted. */
  swap(i: number, j: number): void {
    const [si, sj] = [this.seatOf[i], this.seatOf[j]];
    this.seatOf[i] = sj;
    this.seatOf[j] = si;
    this.systemIn[sj] = i;
    this.systemIn[si] = j;
    for (const e of this.lanesOf[i]) this.lay(e);
    for (const e of this.lanesOf[j]) this.lay(e);
  }

  /**
   * Trades the seats of `i` and `j` when that costs less than `allowed` more, and says how much
   * more it cost; null when it doesn't trade them. Counting stops once the trade can't pass.
   */
  trySwap(i: number, j: number, allowed: number): number | null {
    const longer = this.lengthChange(i, j);
    const mine = this.touch(i, j);
    let before = 0;
    for (const e of mine) before += this.moving[e] + this.still[e];
    if (longer - this.penalty * before >= allowed) return this.untouch(mine);
    for (let k = 0; k < mine.length; k++) {
      for (let l = k + 1; l < mine.length; l++) if (this.clash(mine[k], mine[l])) before--;
    }
    this.work += mine.length * mine.length;
    // The most conflicts the trade may leave and still cost less than allowed.
    const most = before + (allowed - longer) / this.penalty;
    if (most <= 0) return this.untouch(mine);
    this.swap(i, j);
    let after = 0;
    for (const e of mine) after += this.stillOf(e);
    for (let k = 0; k < mine.length && after < most; k++) {
      const e = mine[k];
      for (let l = k + 1; l < mine.length; l++) if (this.clash(e, mine[l])) after++;
      after += this.clashes(e, most - after);
    }
    if (after >= most) {
      this.swap(i, j);
      return this.untouch(mine);
    }
    this.swap(i, j);
    this.recount(mine, -1);
    this.swap(i, j);
    this.recount(mine, 1);
    this.untouch(mine);
    return longer + this.penalty * (after - before);
  }

  /** Seats every system as `seats` says, and counts again. */
  reseat(seats: Int32Array): void {
    this.seatOf.set(seats);
    seats.forEach((seat, i) => (this.systemIn[seat] = i));
    for (let e = 0; e < this.lanes; e++) this.lay(e);
    this.countAll();
  }

  /** Marks the counted lanes of `i` and `j`, each once, for `clashes` to pass over. */
  private touch(i: number, j: number): number[] {
    const mine: number[] = [];
    for (const list of [this.lanesOf[i], this.lanesOf[j]]) {
      for (const e of list) {
        if (e < this.counted || this.touched[e] === 1) continue;
        this.touched[e] = 1;
        mine.push(e);
      }
    }
    return mine;
  }

  private untouch(mine: readonly number[]): null {
    for (const e of mine) this.touched[e] = 0;
    return null;
  }

  /** Takes the touched lanes' conflicts out of the counts (`by` -1) or puts them in (`by` 1). */
  private recount(mine: readonly number[], by: 1 | -1): void {
    for (const e of mine) {
      this.moving[e] = 0;
      this.still[e] = this.stillOf(e);
      for (let f = this.counted; f < this.lanes; f++) {
        if (f === e || !this.clash(e, f)) continue;
        this.moving[e]++;
        if (this.touched[f] === 0) this.moving[f] += by;
      }
      this.work += this.lanes - this.counted;
    }
  }

  /** How many untouched lanes `e` clashes with, stopping at `most`. */
  private clashes(e: number, most: number): number {
    const { ax, ay, bx, by, touched } = this;
    const x0 = Math.min(ax[e], bx[e]) - LANE_TOUCH;
    const x1 = Math.max(ax[e], bx[e]) + LANE_TOUCH;
    const y0 = Math.min(ay[e], by[e]) - LANE_TOUCH;
    const y1 = Math.max(ay[e], by[e]) + LANE_TOUCH;
    let count = 0;
    let f = this.counted;
    for (; f < this.lanes && count < most; f++) {
      if (ax[f] < x0 ? bx[f] < x0 : ax[f] > x1 && bx[f] > x1) continue;
      if (ay[f] < y0 ? by[f] < y0 : ay[f] > y1 && by[f] > y1) continue;
      if (touched[f] === 0 && this.clash(e, f)) count++;
    }
    this.work += f - this.counted;
    return count;
  }

  /** Whether moving lanes `e` and `f` cross or lie along each other. */
  private clash(e: number, f: number): boolean {
    const { ax, ay, bx, by } = this;
    return clash(ax[e], ay[e], bx[e], by[e], ax[f], ay[f], bx[f], by[f]);
  }

  /** What lane `e` runs into, where it is now, among the things that stay. */
  private stillOf(e: number): number {
    const a = this.seatOf[this.from[e]];
    const isInner = e < this.inner;
    const table = isInner ? this.stillInner : this.stillOuter;
    let at: number;
    if (isInner) {
      const b = this.seatOf[this.to[e]];
      at = a < b ? a * this.n + b : b * this.n + a;
    } else at = (e - this.inner) * this.n + a;
    if (table[at] === UNKNOWN) table[at] = this.findStill(e);
    return table[at];
  }

  private findStill(e: number): number {
    const a = { x: this.ax[e], y: this.ay[e] };
    const b = { x: this.bx[e], y: this.by[e] };
    let count = 0;
    for (const s of this.fixedLanes) {
      if (clash(a.x, a.y, b.x, b.y, s.a.x, s.a.y, s.b.x, s.b.y)) count++;
    }
    this.work += this.fixedLanes.length;
    const x0 = Math.min(a.x, b.x) - LANE_TOUCH;
    const x1 = Math.max(a.x, b.x) + LANE_TOUCH;
    const y0 = Math.min(a.y, b.y) - LANE_TOUCH;
    const y1 = Math.max(a.y, b.y) + LANE_TOUCH;
    const through = (p: Pt) =>
      p.x >= x0 && p.x <= x1 && p.y >= y0 && p.y <= y1 && onInside(p, a, b);
    if (this.problem.points.some(through) || this.fixedSystems.some(through)) count++;
    return count;
  }

  /** Writes where lane `e`'s ends are now. */
  private lay(e: number): void {
    const a = this.seatOf[this.from[e]];
    this.ax[e] = this.px[a];
    this.ay[e] = this.py[a];
    if (e >= this.inner) return;
    const b = this.seatOf[this.to[e]];
    this.bx[e] = this.px[b];
    this.by[e] = this.py[b];
  }

  private laneLength(e: number): number {
    const [dx, dy] = [this.ax[e] - this.bx[e], this.ay[e] - this.by[e]];
    return this.pull[e] * Math.sqrt(dx * dx + dy * dy);
  }

  /** The length of system `i`'s lanes from `seat`, leaving out one to `but`, whose length a trade keeps. */
  private reach(i: number, seat: number, but: number): number {
    const x = this.px[seat];
    const y = this.py[seat];
    let sum = 0;
    for (const e of this.lanesOf[i]) {
      let ox = this.bx[e];
      let oy = this.by[e];
      if (e < this.inner) {
        const other = this.from[e] === i ? this.to[e] : this.from[e];
        if (other === but) continue;
        const at = this.seatOf[other];
        ox = this.px[at];
        oy = this.py[at];
      }
      sum += this.pull[e] * Math.sqrt((x - ox) ** 2 + (y - oy) ** 2);
    }
    return sum;
  }

  /** What system `i` pays in `seat` for the gaps to its territory's neighbours, leaving out `but`. */
  private gaps(i: number, seat: number, but: number): number {
    let sum = 0;
    const list = this.beside[i];
    const hold = this.hold[i];
    for (let k = 0; k < list.length; k++) {
      const other = list[k];
      if (other === but) continue;
      const at = this.seatOf[other];
      const dx = this.px[seat] - this.px[at];
      const dy = this.py[seat] - this.py[at];
      const gap = Math.sqrt(dx * dx + dy * dy) - this.together;
      if (gap > 0) sum += hold[k] * gap;
    }
    return sum;
  }

  private drift(i: number, seat: number): number {
    const want = this.problem.wants[i];
    return DRIFT * Math.sqrt((this.px[seat] - want.x) ** 2 + (this.py[seat] - want.y) ** 2);
  }
}

/** The lanes' length and the systems' drift with `seats` taken, whatever territory those split. */
export function stretch(problem: SeatProblem, seats: ArrayLike<number>): number {
  const { points, wants, inner, outer } = problem;
  const apartBy = (a: Pt, b: Pt) => Math.sqrt((a.x - b.x) ** 2 + (a.y - b.y) ** 2);
  let sum = 0;
  for (const [a, b] of inner) sum += apartBy(points[seats[a]], points[seats[b]]);
  for (const [a, end] of outer) sum += apartBy(points[seats[a]], end);
  for (let i = 0; i < wants.length; i++) sum += DRIFT * apartBy(points[seats[i]], wants[i]);
  return sum;
}

/** Whether `a`–`b` and `c`–`d` cross, or lie along each other for some length. */
function clash(
  ax: number,
  ay: number,
  bx: number,
  by: number,
  cx: number,
  cy: number,
  dx: number,
  dy: number,
): boolean {
  if (ax < cx - LANE_TOUCH && ax < dx - LANE_TOUCH && bx < cx - LANE_TOUCH && bx < dx - LANE_TOUCH)
    return false;
  if (ax > cx + LANE_TOUCH && ax > dx + LANE_TOUCH && bx > cx + LANE_TOUCH && bx > dx + LANE_TOUCH)
    return false;
  if (ay < cy - LANE_TOUCH && ay < dy - LANE_TOUCH && by < cy - LANE_TOUCH && by < dy - LANE_TOUCH)
    return false;
  if (ay > cy + LANE_TOUCH && ay > dy + LANE_TOUCH && by > cy + LANE_TOUCH && by > dy + LANE_TOUCH)
    return false;
  const ux = bx - ax;
  const uy = by - ay;
  const vx = dx - cx;
  const vy = dy - cy;
  const c1 = ux * (cy - ay) - uy * (cx - ax);
  const d1 = ux * (dy - ay) - uy * (dx - ax);
  const a2 = vx * (ay - cy) - vy * (ax - cx);
  const b2 = vx * (by - cy) - vy * (bx - cx);
  if (c1 * d1 < 0 && a2 * b2 < 0) return true;
  // Lying along each other takes an end of each side near the other's line; few pairs come this far.
  const u = LANE_TOUCH * Math.sqrt(ux * ux + uy * uy) + 1e-9;
  const v = LANE_TOUCH * Math.sqrt(vx * vx + vy * vy) + 1e-9;
  if (Math.abs(c1) > u && Math.abs(a2) > v) return false;
  if (Math.abs(d1) > u && Math.abs(b2) > v) return false;
  // What `overlapping` asks, without making a point of each end: a line's lanes all come here.
  const cOn = nearLane(cx, cy, ax, ay, bx, by);
  const dOn = nearLane(dx, dy, ax, ay, bx, by);
  const aOn = nearLane(ax, ay, cx, cy, dx, dy);
  const bOn = nearLane(bx, by, cx, cy, dx, dy);
  if (!(cOn || aOn) || !(dOn || bOn)) return false;
  return (
    (cOn && apart(cx, cy, ax, ay) && apart(cx, cy, bx, by)) ||
    (dOn && apart(dx, dy, ax, ay) && apart(dx, dy, bx, by)) ||
    (aOn && apart(ax, ay, cx, cy) && apart(ax, ay, dx, dy)) ||
    (bOn && apart(bx, by, cx, cy) && apart(bx, by, dx, dy)) ||
    (aOn && bOn && cOn && dOn)
  );
}

/** Whether two ends are too far apart to be the same place. */
function apart(ax: number, ay: number, bx: number, by: number): boolean {
  return (ax - bx) * (ax - bx) + (ay - by) * (ay - by) > LANE_TOUCH * LANE_TOUCH;
}

/** Whether `p` comes within `LANE_TOUCH` of the lane `a`–`b`. */
function nearLane(px: number, py: number, ax: number, ay: number, bx: number, by: number): boolean {
  const dx = bx - ax;
  const dy = by - ay;
  const length2 = dx * dx + dy * dy;
  const t = length2 > 0 ? ((px - ax) * dx + (py - ay) * dy) / length2 : 0;
  const s = t < 0 ? 0 : t > 1 ? 1 : t;
  return !apart(px, py, ax + s * dx, ay + s * dy);
}

/** The fixed lanes a moving lane could run into: those that reach the box every end stands in. */
function withinReach({ points, outer, fixedLanes }: SeatProblem): Segment[] {
  const box = { x0: Infinity, y0: Infinity, x1: -Infinity, y1: -Infinity };
  const take = (p: Pt) => {
    box.x0 = Math.min(box.x0, p.x - LANE_TOUCH);
    box.y0 = Math.min(box.y0, p.y - LANE_TOUCH);
    box.x1 = Math.max(box.x1, p.x + LANE_TOUCH);
    box.y1 = Math.max(box.y1, p.y + LANE_TOUCH);
  };
  points.forEach(take);
  for (const [, end] of outer) take(end);
  return fixedLanes.filter(
    ({ a, b }) =>
      Math.max(a.x, b.x) >= box.x0 &&
      Math.min(a.x, b.x) <= box.x1 &&
      Math.max(a.y, b.y) >= box.y0 &&
      Math.min(a.y, b.y) <= box.y1,
  );
}
