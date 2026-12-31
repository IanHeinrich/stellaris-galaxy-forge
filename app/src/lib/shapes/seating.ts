import type { Pt } from "../geometry/pt";
import { spreadOf } from "../geometry/spread";
import { seeded } from "../random";
import { nearestFree } from "./nearestFree";
import { SeatTable, stretch, type SeatProblem } from "./seatTable";

export type { SeatProblem } from "./seatTable";

/** What `settledSeats` takes, as one message to a worker. */
export interface SeatRequest {
  problem: SeatProblem;
  nearest: readonly number[];
  stood?: readonly Pt[];
}

/** How many of a point's nearest points a trade looks at. */
const NEAR = 10;

/** Rounds of drawing linked systems together, and how strongly each holds to where it would stand. */
const PULL_ROUNDS = 12;
const PULL_HOLD = 0.5;

/** The most trades `shorten` weighs for each system. */
const SHORTEN_TURNS = 60;

/**
 * Lane pairs the shake checks for each system, and the least and most it checks in all. A few
 * systems settle in well under a second, and hundreds in a second or two: a tenth of the most
 * leaves a quarter more lanes crossing among those.
 */
const SHAKE_EACH = 70_000;
const SHAKE_LEAST = 4_000_000;
const SHAKE_MOST = 40_000_000;

/** The most lane pairs one untangling checks, which only hundreds of systems reach. */
const UNTANGLE_WORK = 10_000_000;

/** How many times longer than they need be the lanes grow before a moving shape is seated afresh. */
const STALE = 1.4;

/** The share of its cost a seating must fall to before every system may change places for it. */
const WORTH_MOVING = 0.9;

/** How much worse a trade the shake takes, in steps between points: at its start and its end. */
const HOT = 2;
const COLD = 0.05;

/** The shake draws the same numbers each time, so the same shape always settles the same way. */
const SHAKE_SEED = 7;

/** A trade must save this much, so rounding never trades two systems back and forth. */
const LEAST_SAVING = 1e-6;

/**
 * How far a system or the average point may be from where a plain move and resize puts it for the
 * shape to count as the same one, as a share of its spread. A fill's points shift a little as it
 * is laid again.
 */
const SAME_SHAPE = 0.02;

/** How long the lanes were when last seated afresh, and the problem that was for. */
let lastFresh: { problem: SeatProblem; length: number } | null = null;

/**
 * The seat of each system while the shape changes: where it `stood` on the shape before, so the
 * systems hold still as it is dragged. With nowhere they stood, or once the lanes there are
 * `STALE` times as long as they need be, the seats `nearest` gives with trades that shorten the
 * lanes. While the shape only moves, turns or changes size, how long they need be is remembered,
 * not worked out again.
 */
export function liveSeats(
  problem: SeatProblem,
  nearest: () => readonly number[],
  stood?: readonly Pt[],
): number[] {
  if (problem.points.length < 2) return [...nearest()];
  const held = stood && carriedOver(problem.points, stood);
  const length = held ? stretch(problem, held) : Infinity;
  if (held && length <= STALE * lengthNeeded(problem)) return held;
  const { near, step } = neighbours(problem.points);
  const table = new SeatTable(problem, nearest(), near, step);
  shorten(table);
  lastFresh = { problem, length: stretch(problem, table.seatOf) };
  return held && length <= STALE * lastFresh.length ? held : Array.from(table.seatOf);
}

/**
 * About the least the lanes need be, going by `lastFresh`, when `problem` is that one with the
 * shape moved, resized or turned: lanes between systems grow with the shape, and one out to a
 * system that stays shortens by no more than its end moves. 0 for any other problem.
 */
function lengthNeeded({ points, wants, inner, outer }: SeatProblem): number {
  if (lastFresh === null) return 0;
  const was = lastFresh.problem;
  if (was.inner !== inner || was.outer !== outer || was.points.length !== points.length) return 0;
  const [now, before] = [spreadOf(points), spreadOf(was.points)];
  const scale = before.spread > 0 ? now.spread / before.spread : 1;
  const least = SAME_SHAPE * now.spread;
  // Hollowing a shape, or drawing in its arms, moves its points out or in though its size stays.
  const out = meanFrom(points, now.mid) - meanFrom(was.points, before.mid) * scale;
  if (Math.abs(out) > least) return 0;
  const x = wants[0].x - was.wants[0].x * scale;
  const y = wants[0].y - was.wants[0].y * scale;
  const alike = wants.every(
    (p, i) =>
      Math.abs(p.x - was.wants[i].x * scale - x) <= least &&
      Math.abs(p.y - was.wants[i].y * scale - y) <= least,
  );
  if (!alike) return 0;
  if (outer.length === 0) return lastFresh.length * scale;
  const moved = Math.hypot(now.mid.x - before.mid.x, now.mid.y - before.mid.y);
  const grown = Math.abs(now.spread - before.spread) * 2;
  return lastFresh.length * Math.min(1, scale) - outer.length * (moved + grown);
}

/** How far `points` are from `mid` on average. */
function meanFrom(points: readonly Pt[], mid: Pt): number {
  return points.reduce((sum, p) => sum + Math.hypot(p.x - mid.x, p.y - mid.y), 0) / points.length;
}

/**
 * The seat of each system once the shape is still. Shortens and untangles the lanes twice, from
 * the seats `nearest` and from seats with linked systems drawn together, and takes the cheaper.
 * Then trades systems at random, worse trades among them at first, and keeps the cheapest
 * seating it meets. Never costs more than `nearest`, and always gives the same seats for the
 * same problem.
 *
 * Given where the systems `stood` on the shape before, it only untangles them from there, unless
 * the seats above cost less than `WORTH_MOVING` of that: a small gain is not worth every system
 * changing places as a drag ends.
 */
export function settledSeats(
  problem: SeatProblem,
  nearest: readonly number[],
  stood?: readonly Pt[],
): number[] {
  if (problem.points.length < 2) return [...nearest];
  const { near, step } = neighbours(problem.points);
  const first = new SeatTable(problem, nearest, near, step).countAll();
  let best = first;
  for (const start of [nearest, drawnTogether(problem, nearest)]) {
    const table = new SeatTable(problem, start, near, step, first);
    shorten(table);
    table.countAll();
    untangle(table, UNTANGLE_WORK);
    if (table.total() < best.total()) best = table;
  }
  shake(best, Math.min(SHAKE_MOST, Math.max(SHAKE_LEAST, SHAKE_EACH * problem.points.length)));
  untangle(best, UNTANGLE_WORK);
  const held = stood && carriedOver(problem.points, stood);
  if (held) {
    const table = new SeatTable(problem, held, near, step, first).countAll();
    untangle(table, UNTANGLE_WORK);
    if (table.total() <= first.total() && best.total() >= WORTH_MOVING * table.total())
      best = table;
  }
  return Array.from(best.seatOf);
}

/**
 * The seats nearest to where the systems `stood`, with those places laid over `points`: the same
 * seats when the shape only moved, and the nearest to them when it was resized, turned or swapped
 * for another. Null when they stood for another count of systems.
 */
function carriedOver(points: readonly Pt[], stood: readonly Pt[]): number[] | null {
  if (stood.length !== points.length) return null;
  const from = spreadOf(stood);
  const to = spreadOf(points);
  const scale = from.spread > 0 ? to.spread / from.spread : 1;
  const places = stood.map((p) => ({
    x: to.mid.x + (p.x - from.mid.x) * scale,
    y: to.mid.y + (p.y - from.mid.y) * scale,
  }));
  return nearestFree(places, points);
}

/** Each point's `NEAR` nearest others, nearest first, and the average distance to the nearest. */
function neighbours(points: readonly Pt[]): { near: Int32Array[]; step: number } {
  const n = points.length;
  const size = Math.min(NEAR, n - 1);
  const far = new Float64Array(size);
  let sum = 0;
  const near = points.map((p, i) => {
    const list = new Int32Array(size);
    let count = 0;
    for (let j = 0; j < n; j++) {
      if (j === i) continue;
      const q = points[j];
      const d = (p.x - q.x) * (p.x - q.x) + (p.y - q.y) * (p.y - q.y);
      if (count === size && d >= far[size - 1]) continue;
      let at = count < size ? count++ : size - 1;
      while (at > 0 && far[at - 1] > d) {
        far[at] = far[at - 1];
        list[at] = list[at - 1];
        at--;
      }
      far[at] = d;
      list[at] = j;
    }
    sum += Math.sqrt(far[0]);
    return list;
  });
  return { near, step: sum / n };
}

/** Finds each system in the seats by `i`'s and by those of the systems it is joined to, once. */
class Partners {
  private readonly found: number[] = [];
  /** The turn each system was last found on. */
  private readonly on: Int32Array;
  private turn = 0;

  constructor(private readonly table: SeatTable) {
    this.on = new Int32Array(table.n);
  }

  /** The systems `i` might trade with; the same list is used again for the next. */
  of(i: number): readonly number[] {
    const { table, found, on } = this;
    found.length = 0;
    on[i] = ++this.turn;
    this.addNear(table.seatOf[i]);
    for (const j of table.joined[i]) this.addNear(table.seatOf[j]);
    return found;
  }

  private addNear(seat: number): void {
    const { systemIn, near } = this.table;
    const by = near[seat];
    for (let k = 0; k < by.length; k++) {
      const j = systemIn[by[k]];
      if (this.on[j] === this.turn) continue;
      this.on[j] = this.turn;
      this.found.push(j);
    }
  }
}

/** Trades seats while a trade shortens the lanes, looking again at every system a trade touches. */
function shorten(table: SeatTable): void {
  const { n } = table;
  const partners = new Partners(table);
  const queue = Array.from({ length: n }, (_, i) => i);
  const queued = new Uint8Array(n).fill(1);
  const again = (i: number) => {
    if (queued[i] === 1) return;
    queued[i] = 1;
    queue.push(i);
  };
  for (let at = 0; at < queue.length && at < n * SHORTEN_TURNS; at++) {
    const i = queue[at];
    queued[i] = 0;
    let best = -LEAST_SAVING;
    let pick = -1;
    for (const j of partners.of(i)) {
      const change = table.lengthChange(i, j);
      if (change >= best) continue;
      best = change;
      pick = j;
    }
    if (pick === -1) continue;
    table.swap(i, pick);
    again(i);
    again(pick);
    table.joined[i].forEach(again);
    table.joined[pick].forEach(again);
  }
}

/**
 * Trades the systems whose lanes run into something while a trade makes the whole cheaper, for
 * at most `work` checks of lane pairs. A system with nothing to gain is passed over until its
 * seat, a joined system's seat or its conflicts change.
 */
function untangle(table: SeatTable, work: number): void {
  const until = table.work + work;
  const settled = new Array<string | null>(table.n).fill(null);
  const partners = new Partners(table);
  for (let traded = true; traded;) {
    traded = false;
    for (let i = 0; i < table.n; i++) {
      const state = standing(table, i);
      if (state === null || state === settled[i]) continue;
      let moved = false;
      for (const j of partners.of(i)) {
        if (table.work >= until) return;
        if (table.trySwap(i, j, -LEAST_SAVING) !== null) moved = true;
      }
      if (moved) traded = true;
      else settled[i] = state;
    }
  }
}

/** What decides whether system `i` has a trade to gain by; null when its lanes run into nothing. */
function standing(table: SeatTable, i: number): string | null {
  const conflicts = table.conflictsOf(i);
  if (conflicts === 0) return null;
  return `${conflicts}:${table.seatOf[i]}:${table.joined[i].map((j) => table.seatOf[j]).join()}`;
}

/**
 * Trades systems at random for `work` checks of lane pairs, taking a worse trade the less often
 * the worse it is and the later it comes, and leaves the table as the cheapest it was.
 */
function shake(table: SeatTable, work: number): void {
  const rand = seeded(SHAKE_SEED);
  const pick = (n: number) => Math.min(n - 1, Math.floor(rand() * n));
  const { n, near, step } = table;
  const start = table.work;
  // Weighing a trade costs a little even when no lane is checked.
  let turns = 0;
  let now = 0;
  let least = 0;
  let cheapest = Int32Array.from(table.seatOf);
  for (;;) {
    const done = (table.work - start + turns * 20) / work;
    if (done >= 1) break;
    turns++;
    const heat = HOT * step * Math.pow(COLD / HOT, done);
    const i = pick(n);
    const joined = table.joined[i];
    const draw = rand();
    let seat: number;
    if (draw < 0.65 && joined.length > 0) {
      const by = near[table.seatOf[joined[pick(joined.length)]]];
      seat = by[pick(by.length)];
    } else if (draw < 0.95) {
      const by = near[table.seatOf[i]];
      seat = by[pick(by.length)];
    } else seat = pick(n);
    const j = table.systemIn[seat];
    if (j === i) continue;
    const change = table.trySwap(i, j, -heat * Math.log(1 - rand()));
    if (change === null) continue;
    now += change;
    if (now < least - LEAST_SAVING) {
      least = now;
      cheapest = Int32Array.from(table.seatOf);
    }
  }
  table.reseat(cheapest);
}

/**
 * Seats with linked systems drawn together: each round moves where a system would stand halfway
 * to the middle of its lanes' other ends, spreads them all back over the shape, and matches them
 * to points again. The round with the shortest lanes is kept.
 */
function drawnTogether(problem: SeatProblem, nearest: readonly number[]): readonly number[] {
  const { points, wants, inner, outer, territory } = problem;
  const n = points.length;
  const whole = spreadOf(points);
  const lengthOf = (seats: readonly number[]) => {
    const to = (i: number, p: Pt) => Math.hypot(points[seats[i]].x - p.x, points[seats[i]].y - p.y);
    let sum = 0;
    for (const [a, b] of [...inner, ...territory]) sum += to(a, points[seats[b]]);
    for (const [a, end] of outer) sum += to(a, end);
    return sum;
  };
  let seats = nearest;
  let best = nearest;
  let shortest = lengthOf(nearest);
  let aims = wants.map((p) => ({ x: p.x, y: p.y }));
  for (let round = 0; round < PULL_ROUNDS; round++) {
    const sums = wants.map((p) => ({ x: PULL_HOLD * p.x, y: PULL_HOLD * p.y, weight: PULL_HOLD }));
    const pull = (i: number, p: Pt) => {
      sums[i].x += p.x;
      sums[i].y += p.y;
      sums[i].weight++;
    };
    for (const [a, b] of [...inner, ...territory]) {
      pull(a, points[seats[b]]);
      pull(b, points[seats[a]]);
    }
    for (const [a, end] of outer) pull(a, end);
    aims = aims.map((p, i) => ({
      x: (p.x + sums[i].x / sums[i].weight) / 2,
      y: (p.y + sums[i].y / sums[i].weight) / 2,
    }));
    const { mid, spread } = spreadOf(aims);
    const scale = spread > 0 ? whole.spread / spread : 1;
    const spreadOut = Array.from({ length: n }, (_, i) => ({
      x: whole.mid.x + (aims[i].x - mid.x) * scale,
      y: whole.mid.y + (aims[i].y - mid.y) * scale,
    }));
    seats = nearestFree(spreadOut, points);
    const length = lengthOf(seats);
    if (length >= shortest) continue;
    shortest = length;
    best = seats;
  }
  return best;
}
