import { LANE_TOUCH, overlapping } from "../geometry/laneTouch";
import { comparePairs, PairSet, pairOf, pairSet, type Pair } from "../geometry/pairs";
import type { Pt } from "../geometry/pt";
import { SEGMENT_CELL, SegmentIndex, segmentsCross } from "../geometry/segments";
import { UnionFind } from "../geometry/unionFind";
import { PointGrid } from "../placement/pointGrid";
import { Cells } from "./nearestFree";

/** The lanes of an arranged selection, and what decides which of them may be swapped for others. */
export interface SwapProblem {
  /** Where each arranged system stands, by id. */
  at: ReadonlyMap<number, Pt>;
  /** The lanes between arranged systems, and those of them that run into something. */
  lanes: readonly Pair[];
  crossing: readonly Pair[];
  /** Every other lane of the galaxy, none of which changes. */
  others: readonly Pair[];
  /** Whether a lane between two places runs into a system, or a lane of `others`. */
  blocked: (a: Pt, b: Pt) => boolean;
  /** Whether a lane lies within one empire, and is cut only when that saves much. */
  within: (a: number, b: number) => boolean;
  /** Whether two systems are kept apart from a lane. */
  apart: (a: number, b: number) => boolean;
}

/** How many times more a lane within an empire has to run into than another to be cut before it. */
const WITHIN_HOLD = 3;

/** How many of the nearest systems across a gap each system is tried with to close it. */
const ACROSS = 8;

/** The longest new lane that only makes up for one cut, in steps between neighbouring systems. */
const LONGEST_STEPS = 2.5;

/** A lane that could be laid. */
interface Candidate {
  lane: Pair;
  length: number;
}

const byStep = (p: Candidate, q: Candidate) => p.length - q.length || comparePairs(p.lane, q.lane);

/** Points every `SEGMENT_CELL` along `a`–`b`, both ends included. */
function along(a: Pt, b: Pt): Pt[] {
  const n = Math.max(1, Math.ceil(Math.hypot(b.x - a.x, b.y - a.y) / SEGMENT_CELL));
  return Array.from({ length: n + 1 }, (_, k) => ({
    x: a.x + ((b.x - a.x) * k) / n,
    y: a.y + ((b.y - a.y) * k) / n,
  }));
}

/** Whether `a`–`b` crosses a lane of `lanes`, or lies along one other than itself. */
export function meetsLane(lanes: SegmentIndex, a: Pt, b: Pt): boolean {
  if (lanes.crosses(a, b)) return true;
  return lanes
    .near(along(a, b), SEGMENT_CELL / 2 + LANE_TOUCH)
    .some((s) => (s.a !== a || s.b !== b) && overlapping(a, b, s.a, s.b));
}

/** How far a system usually stands from the one nearest it, the middle one of all of `points`. */
function stepOf(points: readonly Pt[]): number {
  const steps = points
    .map((p, i) => {
      let least = Infinity;
      points.forEach((q, j) => {
        if (j !== i) least = Math.min(least, (p.x - q.x) ** 2 + (p.y - q.y) ** 2);
      });
      return least;
    })
    .sort((p, q) => p - q);
  return Math.sqrt(steps[steps.length >> 1] ?? 0);
}

/** How far from every arranged system a lane may pass, in steps between neighbouring ones. */
const GAP_STEPS = 1.75;

/**
 * Whether a lane goes over a part of the shape with no systems, such as the hollow of a ring or
 * the notch between two arms: somewhere along it, no point of `points` is within `GAP_STEPS`.
 */
export function gapCrosser(points: readonly Pt[]): (a: Pt, b: Pt) => boolean {
  const reach = GAP_STEPS * stepOf(points);
  const grid = new PointGrid(Math.max(reach, 1));
  for (const p of points) grid.add(p);
  return (a, b) => {
    const length = Math.hypot(b.x - a.x, b.y - a.y);
    // Nowhere on a shorter lane is further than `reach` from one of its own ends.
    if (length <= 2 * reach) return false;
    const n = Math.ceil((2 * length) / reach);
    for (let k = 1; k < n; k++) {
      const p = { x: a.x + ((b.x - a.x) * k) / n, y: a.y + ((b.y - a.y) * k) / n };
      if (!grid.within(p.x, p.y, reach)) return true;
    }
    return false;
  };
}

/**
 * Swaps the lanes that run into something for others nearby that run into nothing, and leaves
 * the rest. It cuts the lane in the most crossings first, so few are cut, and lays at most one
 * for each: first one that joins again what the cut parted, then one from a system that lost a
 * lane to a near one. A cut that parts systems nothing else can join is taken back, and no new
 * lane joins systems that were apart, so every system reaches just the ones it did.
 */
export function swapCrossing(problem: SwapProblem): { cut: Pair[]; added: Pair[] } {
  const { at, blocked, apart } = problem;
  const place = (id: number) => at.get(id)!;
  const lengthOf = ([a, b]: Pair) => Math.hypot(place(a).x - place(b).x, place(a).y - place(b).y);

  const cut = pairSet(cutLanes(problem, lengthOf));
  const lanes = new SegmentIndex();
  const has = new PairSet();
  const ids = [...at.keys()];
  const places = [...at.values()];
  const cells = new Cells(places);
  /** The `most` shortest lanes from `a` to systems `takes` holds for, none longer than `longest`. */
  const nearest = (
    a: number,
    takes: (b: number) => boolean,
    most: number,
    longest = Infinity,
  ): Candidate[] => {
    const from = place(a);
    const best: { k: number; length: number }[] = [];
    let limit = longest;
    cells.outward(
      from,
      (k) => {
        const dx = places[k].x - from.x;
        const dy = places[k].y - from.y;
        const length = Math.sqrt(dx * dx + dy * dy);
        if (length > limit || ids[k] === a || !takes(ids[k])) return;
        // Two as near go by their place among the systems, whichever cell is met first.
        const after = (o: { k: number; length: number }) =>
          o.length > length || (o.length === length && o.k > k);
        let i = best.length;
        while (i > 0 && after(best[i - 1])) i--;
        best.splice(i, 0, { k, length });
        if (best.length > most) best.pop();
        if (best.length === most) limit = Math.min(limit, best[most - 1].length);
      },
      (beyond) => beyond > limit,
    );
    return best.map(({ k, length }) => ({ lane: pairOf(a, ids[k]), length }));
  };
  const lay = ([a, b]: Pair) => {
    lanes.add(place(a), place(b));
    has.add(a, b);
  };
  const clear = ([a, b]: Pair) =>
    !blocked(place(a), place(b)) && !meetsLane(lanes, place(a), place(b));
  for (const lane of problem.lanes) if (!cut.has(...lane)) lay(lane);
  const byLength = (a: Pair, b: Pair) => lengthOf(a) - lengthOf(b) || comparePairs(a, b);
  // With the others gone, a lane cut early may fit after all.
  let gone = cut.sorted().sort(byLength);
  gone = gone.filter((lane) => {
    if (!clear(lane)) return true;
    lay(lane);
    return false;
  });

  const added: Pair[] = [];
  const add = (lane: Pair) => {
    lay(lane);
    added.push(lane);
  };
  const free = (lane: Pair) => !has.has(...lane) && !apart(...lane) && clear(lane);

  const indexOf = new Map<number, number>();
  const nodeOf = (id: number) => {
    if (!indexOf.has(id)) indexOf.set(id, indexOf.size);
    return indexOf.get(id)!;
  };
  ids.forEach(nodeOf);
  problem.others.flat().forEach(nodeOf);
  const joinedBy = (pairs: Iterable<Pair>) => {
    const joined = new UnionFind(indexOf.size);
    for (const [a, b] of pairs) joined.union(nodeOf(a), nodeOf(b));
    return joined;
  };
  const before = joinedBy([...problem.others, ...problem.lanes]);
  const joinedBefore = ([a, b]: Pair) => before.find(nodeOf(a)) === before.find(nodeOf(b));
  const parts = joinedBy([...problem.others, ...has.values()]);
  const partOf = (id: number) => parts.find(nodeOf(id));
  const isParted = ([a, b]: Pair) => partOf(a) !== partOf(b);
  const join = (lane: Pair) => parts.union(nodeOf(lane[0]), nodeOf(lane[1]));
  // Any two parts that were one may be joined, since a third can stand between the ends of a cut.
  for (let joined = gone.some(isParted); joined;) {
    const sizes = new Map<number, number>();
    for (const id of ids) sizes.set(partOf(id), (sizes.get(partOf(id)) ?? 0) + 1);
    const largest = [...sizes].reduce((p, q) => (q[1] > p[1] ? q : p))[0];
    const across = ids
      .filter((a) => partOf(a) !== largest)
      .flatMap((a) => nearest(a, (b) => isParted([a, b]) && joinedBefore([a, b]), ACROSS));
    joined = false;
    for (const { lane } of across.sort(byStep)) {
      if (!isParted(lane) || !free(lane)) continue;
      add(lane);
      join(lane);
      joined = true;
    }
  }
  gone = gone.filter((lane) => {
    if (!isParted(lane)) return true;
    lay(lane);
    join(lane);
    return false;
  });

  const lost = new Map<number, number>();
  const count = ([a, b]: Pair, by: number) => {
    for (const id of [a, b]) lost.set(id, (lost.get(id) ?? 0) + by);
  };
  for (const lane of gone) count(lane, 1);
  for (const lane of added) count(lane, -1);
  const losers = [...lost.keys()];
  const steps = losers.map((a) => nearest(a, () => true, 1)[0]?.length ?? 0);
  const longest = (LONGEST_STEPS * steps.reduce((p, q) => p + q, 0)) / steps.length;
  const seen = new PairSet();
  const short = losers
    .flatMap((a) => nearest(a, () => true, Infinity, longest))
    .filter(({ lane: [a, b] }) => {
      const first = !seen.has(a, b);
      seen.add(a, b);
      return first && joinedBefore([a, b]);
    })
    .sort(byStep)
    .map(({ lane }) => lane);
  const lacksLane = (id: number) => (lost.get(id) ?? 0) > 0;
  for (const ends of [2, 1]) {
    for (const lane of short) {
      if (added.length >= gone.length) break;
      if (lane.filter(lacksLane).length < ends || !free(lane)) continue;
      add(lane);
      count(lane, -1);
    }
  }
  return { cut: gone.sort(comparePairs), added: added.sort(comparePairs) };
}

/** The lanes to cut so that no two of the rest cross, taking the one in the most crossings each time. */
function cutLanes(
  { at, crossing, blocked, within }: SwapProblem,
  lengthOf: (lane: Pair) => number,
): Pair[] {
  const ends = crossing.map(([a, b]) => ({ a: at.get(a)!, b: at.get(b)! }));
  const meets: number[][] = crossing.map(() => []);
  const boxes = ends.map(({ a, b }) => ({
    x0: Math.min(a.x, b.x) - LANE_TOUCH,
    y0: Math.min(a.y, b.y) - LANE_TOUCH,
    x1: Math.max(a.x, b.x) + LANE_TOUCH,
    y1: Math.max(a.y, b.y) + LANE_TOUCH,
  }));
  ends.forEach((s, i) => {
    const box = boxes[i];
    for (let j = i + 1; j < ends.length; j++) {
      const p = boxes[j];
      if (p.x0 > box.x1 || p.x1 < box.x0 || p.y0 > box.y1 || p.y1 < box.y0) continue;
      const o = ends[j];
      if (!segmentsCross(s.a, s.b, o.a, o.b) && !overlapping(s.a, s.b, o.a, o.b)) continue;
      meets[i].push(j);
      meets[j].push(i);
    }
  });
  const into = meets.map((list, i) => list.length + (blocked(ends[i].a, ends[i].b) ? 1 : 0));
  const hold = crossing.map(([a, b]) => (within(a, b) ? WITHIN_HOLD : 1));
  const longest = Math.max(1, ...crossing.map(lengthOf));
  const cut: Pair[] = [];
  for (;;) {
    let most = 0;
    let pick = -1;
    into.forEach((n, i) => {
      if (n <= 0) return;
      // Of two in as many crossings, the longer goes.
      const worth = (n + (0.5 * lengthOf(crossing[i])) / longest) / hold[i];
      if (worth <= most) return;
      most = worth;
      pick = i;
    });
    if (pick === -1) return cut;
    cut.push(crossing[pick]);
    into[pick] = 0;
    for (const j of meets[pick]) into[j]--;
  }
}
