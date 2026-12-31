import type { SystemMove } from "../../generated/SystemMove";
import type { SystemNode } from "../../generated/SystemNode";
import { LANE_TOUCH, onInside, overlapping } from "../geometry/laneTouch";
import type { MeshPoint } from "../geometry/mesh";
import { comparePairs, PairMap, PairSet, pairOf, type Pair } from "../geometry/pairs";
import type { Pt } from "../geometry/pt";
import { SEGMENT_CELL, SegmentIndex, type Segment } from "../geometry/segments";
import { spreadOf } from "../geometry/spread";
import { copies, type Symmetry } from "../geometry/symmetry";
import type { MapExtent } from "../guides";
import { t } from "../i18n";
import { PlacementGround } from "../placement/ground";
import { laneIndex, provisionalId, provisionalIndex } from "../placement/lanes";
import { ON_TOP, SAMPLE_CAP } from "../placement/limits";
import { PointGrid } from "../placement/pointGrid";
import { SpatialGrid } from "../spatialGrid";
import { FollowGround } from "../placement/ground";
import { spacingFor } from "./arrangeSpacing";
import { nearestFree } from "./nearestFree";
import { liveSeats, type SeatProblem, type SeatRequest } from "./seating";
import { shapePlacement } from "./placement";
import type { PlacementRules } from "../placement/rules";
import {
  ARRANGE_NEEDS_TWO,
  ARRANGE_SYMMETRY,
  arrangeOverCap,
  arrangeShortfall,
  arrangeTooSmall,
} from "./shapeCopy";
import { centreOf, specOf } from "./specs";
import type {
  Arrangement,
  Fill,
  PendingShape,
  ShapeLanes,
  ShapePreview,
  ShapeGround,
} from "./types";

export { nearestFree, spreadOf };

/** The most systems one Arrange moves, as many as one shape places. */
export const ARRANGE_CAP = SAMPLE_CAP;

const SYMMETRY_OFF: Symmetry = { kind: "off" };

/** Lanes off: what Keep and Clear lay. */
const NO_LANES: ShapeLanes = { follow: false, mode: "off", islands: false };

/** How Arrange chooses which system takes which point. */
export type Seating =
  /** The nearest free point, whatever the lanes. */
  | { by: "nearest" }
  /**
   * Linked systems together. `stood` is where the last preview moved each system: they take
   * exactly those places while the shape still has them, and hold near them once it changes.
   */
  | { by: "links"; stood?: readonly SystemMove[] };

/** A pending shape that arranges systems. */
export type ArrangingShape = PendingShape & { purpose: { kind: "arrange" } };

/** The galaxy a selection is arranged in, read once per preview. */
export interface ArrangeGround {
  /** Every system, the selection's among them. */
  systems: ReadonlyMap<number, SystemNode>;
  extent: MapExtent;
  /** The least gap and edge of the path the document takes systems by; the cap is the count. */
  rules: PlacementRules;
  symmetry: Symmetry;
  laneDensity: number;
}

/**
 * Why `count` selected systems can't be arranged under `symmetry`, whatever the shape; null
 * when they can. Under symmetry the shape's images would need systems the selection doesn't
 * hold, so Arrange works with it off.
 */
export function arrangeRefusal(count: number, symmetry: Symmetry): string | null {
  if (copies(symmetry) > 1) return t(ARRANGE_SYMMETRY);
  if (count < 2) return t(ARRANGE_NEEDS_TWO);
  return count > ARRANGE_CAP ? arrangeOverCap(ARRANGE_CAP) : null;
}

/**
 * `points` moved and scaled about where they stand on average onto `pending`'s shape, as far
 * out as its size at the farthest, so each goes to the point on the shape's side it was on.
 */
function onto(points: readonly Pt[], pending: PendingShape): Pt[] {
  const { mid, spread } = spreadOf(points);
  const spec = specOf(pending.shape);
  const scale = spread > 0 ? spec.size(pending.shape) / spread : 1;
  const c = centreOf(pending.shape);
  return points.map((p) => ({ x: c.x + (p.x - mid.x) * scale, y: c.y + (p.y - mid.y) * scale }));
}

/** The galaxy without the selection, which the shape is laid into, and what is read of the two. */
interface Others {
  systems: ReadonlyMap<number, SystemNode>;
  ground: PlacementGround;
  /** Their lanes, which a kept lane must not run into. */
  lanes: SegmentIndex<MeshPoint>;
  /** The lanes between the selection's systems, and those out to others. */
  inner: readonly Pair[];
  outer: readonly Pair[];
  /** The same for a seating, by place in the selection, and what stays where it is. */
  seats: Pick<SeatProblem, "inner" | "outer" | "fixedLanes" | "fixedSystems">;
}

/** The last `Others` built, kept while the galaxy and the selection are the same. */
let othersCache: { systems: ReadonlyMap<number, SystemNode>; key: string; others: Others } | null =
  null;

/** The galaxy without `ids`, built again only when the systems or the selection change. */
function othersOf(systems: ReadonlyMap<number, SystemNode>, ids: readonly number[]): Others {
  const key = ids.join(",");
  if (othersCache?.systems === systems && othersCache.key === key) return othersCache.others;
  const indexOf = new Map(ids.map((id, i) => [id, i]));
  const kept = new Map([...systems].filter(([id]) => !indexOf.has(id)));
  const grid = new SpatialGrid();
  grid.build(kept.values());
  const lanes = laneIndex(kept);
  const { inner, outer } = lanesOf(systems, new Set(ids));
  const others = {
    systems: kept,
    ground: new PlacementGround(kept, grid, SYMMETRY_OFF),
    lanes,
    inner,
    outer,
    seats: {
      inner: inner.map(([a, b]) => [indexOf.get(a)!, indexOf.get(b)!] as const),
      outer: outer.map(([a, b]) => {
        const [mine, other] = indexOf.has(a) ? [a, b] : [b, a];
        return [indexOf.get(mine)!, kept.get(other)!] as const;
      }),
      fixedLanes: lanes.all(),
      fixedSystems: [...kept.values()],
    },
  };
  othersCache = { systems, key, others };
  return others;
}

/** The lanes with at least one end among `ids`: those between two of them, and those out to other systems. */
function lanesOf(
  systems: ReadonlyMap<number, SystemNode>,
  ids: ReadonlySet<number>,
): { inner: Pair[]; outer: Pair[] } {
  const inner = new PairSet();
  const outer = new PairSet();
  for (const id of ids) {
    for (const lane of systems.get(id)?.lanes ?? []) {
      if (!systems.has(lane.to)) continue;
      (ids.has(lane.to) ? inner : outer).add(id, lane.to);
    }
  }
  return { inner: inner.sorted(), outer: outer.sorted() };
}

/** Whether `a` and `b` are kept apart from a lane. */
function prevented(systems: ReadonlyMap<number, SystemNode>, a: number, b: number): boolean {
  return (
    systems.get(a)?.prevented.includes(b) === true || systems.get(b)?.prevented.includes(a) === true
  );
}

/** Points every `SEGMENT_CELL` along `a`–`b`, both ends included. */
function along(a: Pt, b: Pt): Pt[] {
  const n = Math.max(1, Math.ceil(Math.hypot(b.x - a.x, b.y - a.y) / SEGMENT_CELL));
  return Array.from({ length: n + 1 }, (_, k) => ({
    x: a.x + ((b.x - a.x) * k) / n,
    y: a.y + ((b.y - a.y) * k) / n,
  }));
}

/** Where the systems and lanes stand once arranged, which a kept lane is checked against. */
interface After {
  others: Others;
  /** The arranged systems at their points. */
  moved: PointGrid;
  /** The lanes the arranged systems end up with. */
  lanes: SegmentIndex;
}

/**
 * Whether the lane `a`–`b` runs into something once the systems move: crosses another lane, lies
 * along one, or passes through a system that isn't one of its ends.
 */
function runsInto(a: Pt, b: Pt, after: After): boolean {
  const { others, moved, lanes } = after;
  if (others.lanes.crosses(a, b) || lanes.crosses(a, b)) return true;
  const samples = along(a, b);
  const reach = SEGMENT_CELL / 2 + LANE_TOUCH;
  const lying = (s: Segment) => (s.a !== a || s.b !== b) && overlapping(a, b, s.a, s.b);
  if (others.lanes.near(samples, reach).some(lying)) return true;
  if (lanes.near(samples, reach).some(lying)) return true;
  const x0 = Math.min(a.x, b.x) - LANE_TOUCH;
  const y0 = Math.min(a.y, b.y) - LANE_TOUCH;
  const x1 = Math.max(a.x, b.x) + LANE_TOUCH;
  const y1 = Math.max(a.y, b.y) + LANE_TOUCH;
  if (moved.someInBox(x0, y0, x1, y1, (p) => onInside(p, a, b))) return true;
  let through = false;
  others.ground.grid.forEachIn(x0, y0, x1, y1, (s) => {
    through ||= onInside(s, a, b);
  });
  return through;
}

/** What arranging `count` systems does when it is refused for `refusal`: nothing. */
function refusedArrangement(refusal: string, count: number): Arrangement {
  return { count, moves: [], cut: [], added: [], crossing: [], refusal };
}

/** A preview with no points, refused for `refusal`. */
function refused(refusal: string, count: number): ShapePreview {
  return {
    points: [],
    pairs: [],
    left: [],
    outside: [],
    overlaps: 0,
    crowded: 0,
    capped: false,
    interleaved: null,
    classes: null,
    arranged: refusedArrangement(refusal, count),
  };
}

/** The fill that lays `n` points: an outline of `n`, or a fill as it is, spread by `arrangeSpacing`. */
function fillFor(fill: Fill, n: number): Fill {
  return fill.kind === "outline" ? { kind: "outline", count: n } : fill;
}

function pairSet(pairs: Iterable<Pair>): PairSet {
  const set = new PairSet();
  for (const [a, b] of pairs) set.add(a, b);
  return set;
}

/** No lanes out to others, when those are taken out. */
const NO_OUTER: SeatProblem["outer"] = [];

/** Where `stood` put each of `ids`, in their order; undefined when it lacks one. */
function placesOf(stood: readonly SystemMove[] | undefined, ids: readonly number[]) {
  const last = new Map(stood?.map((m) => [m.system, m]));
  const places = ids.flatMap((id) => last.get(id) ?? []);
  return places.length === ids.length ? places : undefined;
}

/** The point each of `places` is exactly on, one to a point; null when the shape has moved from under any. */
function samePoints(places: readonly Pt[], points: readonly Pt[]): number[] | null {
  const keyOf = (p: Pt) => `${p.x},${p.y}`;
  const at = new Map(points.map((p, j) => [keyOf(p), j]));
  const seats = places.map((p) => at.get(keyOf(p)));
  return new Set(seats).size === points.length && !seats.includes(undefined)
    ? (seats as number[])
    : null;
}

/** The systems `ids` moved to `points`, one per point in the points' order. */
export function movesTo(
  ids: readonly number[],
  points: readonly Pt[],
  seats: readonly number[],
): SystemMove[] {
  const systemAt = new Array<number>(points.length);
  seats.forEach((j, i) => (systemAt[j] = ids[i]));
  return points.map((p, j) => ({ system: systemAt[j], x: p.x, y: p.y }));
}

/** A selection laid over a shape with a point for each of its systems, before any takes one. */
interface LaidOver {
  ids: number[];
  others: Others;
  laid: PendingShape;
  shapeGround: ShapeGround;
  options: { spacing: number | undefined; clear: number };
  placed: ShapePreview;
  /** Where each system would stand with the selection laid over the shape. */
  wants: Pt[];
  /** The nearest free point to where each would stand, worked out when first asked for. */
  nearest: () => number[];
}

/** `pending`'s selection laid over its shape, or the preview that says why it doesn't fit. */
function layOver(pending: ArrangingShape, ground: ArrangeGround): LaidOver | ShapePreview {
  const { systems, rules } = ground;
  const { purpose } = pending;
  const ids = [...new Set(purpose.ids)].filter((id) => systems.has(id));
  const n = ids.length;
  const refusal = arrangeRefusal(n, ground.symmetry);
  if (refusal !== null) return refused(refusal, n);

  const others = othersOf(systems, ids);
  const laid: PendingShape = {
    ...pending,
    fill: fillFor(pending.fill, n),
    lanes: NO_LANES,
    skipNear: false,
  };
  const { fill } = laid;
  const spacing = fill.kind === "outline" ? undefined : spacingFor({ ...laid, fill }, rules, n);
  if (spacing === null) return refused(arrangeTooSmall(n), n);
  const shapeGround = {
    placement: others.ground,
    extent: ground.extent,
    rules: { ...rules, cap: n },
    starWeights: null,
    laneDensity: ground.laneDensity,
  };
  const options = { spacing, clear: Math.max(ON_TOP, rules.minGap) };
  const placed = shapePlacement(laid, shapeGround, options);
  const { points } = placed;
  if (points.length < n) {
    return {
      ...placed,
      arranged: refusedArrangement(arrangeShortfall(n, points.length, placed), n),
    };
  }

  const wants = onto(
    ids.map((id) => systems.get(id)!),
    pending,
  );
  let found: number[] | undefined;
  const nearest = () => (found ??= nearestFree(wants, points));
  return { ids, others, laid, shapeGround, options, placed, wants, nearest };
}

/** What seating the selection weighs: every lane between its systems, and those out to others that stay. */
function problemOf(over: LaidOver, purpose: ArrangingShape["purpose"]): SeatProblem {
  const { placed, wants, others } = over;
  const keep = purpose.lanes === "keep";
  const outer = keep || !purpose.alsoOuter ? others.seats.outer : NO_OUTER;
  return { ...others.seats, points: placed.points, wants, outer, innerStays: keep };
}

/**
 * What settling `pending`'s linked systems takes, as plain data a worker can be sent, and the
 * systems and points its answer pairs up; null when the shape can't be arranged into.
 */
export function seatsToSettle(
  pending: ArrangingShape,
  ground: ArrangeGround,
  stood: readonly SystemMove[] | undefined,
): { ids: readonly number[]; request: SeatRequest } | null {
  const over = layOver(pending, ground);
  if ("points" in over) return null;
  const { ids, nearest } = over;
  const problem = problemOf(over, pending.purpose);
  const bare = ({ x, y }: Pt): Pt => ({ x, y });
  const outer = problem.outer.map(([i, end]) => [i, bare(end)] as const);
  const fixedSystems = problem.fixedSystems.map(bare);
  const request = { problem: { ...problem, outer, fixedSystems }, nearest: nearest() };
  return { ids, request: { ...request, stood: placesOf(stood, ids) } };
}

/**
 * Where arranging `pending`'s selection onto it would move each system, and what it does with
 * their lanes. The points are laid as for adding as many systems as are selected, into the
 * galaxy without them: an outline takes that count, and a fill the widest spacing that lays it.
 * Each system goes to the nearest free point, measured with the selection laid over the shape
 * (centre on centre, its spread on the shape's size), so the order round a ring follows where
 * they were wherever the shape is. Seated by links, they trade points from there so that
 * linked systems stand together.
 *
 * Refused under symmetry, where the shape's images have no systems to move, and when fewer
 * points fit than systems: for points past the edge, too close to each other, or too close to a
 * system left where it is, which is within `ON_TOP` in any document and the rules' gap where
 * that is wider, so no system lands on another.
 *
 * Keep leaves every lane, and names those that would cross, lie along another lane or pass
 * through a system once moved. Clear takes out the lanes between selected systems, and Rebuild
 * takes them out and lays new ones as a shape adding systems would, never one the galaxy keeps
 * apart or keeps already. With `alsoOuter` both take out the lanes to other systems too;
 * otherwise those stay and stretch to follow. A lane Rebuild would lay again stays as it is.
 */
export function arrangement(
  pending: ArrangingShape,
  ground: ArrangeGround,
  seating: Seating = { by: "nearest" },
): ShapePreview {
  const { systems } = ground;
  const { purpose } = pending;
  const over = layOver(pending, ground);
  if ("points" in over) return over;
  const { ids, others, laid, shapeGround, options, placed, nearest } = over;
  const { inner, outer } = others;
  const n = ids.length;
  const { points } = placed;
  const at = (id: number): Pt => systems.get(id)!;

  const stood = seating.by === "links" ? placesOf(seating.stood, ids) : undefined;
  const pointOf =
    seating.by === "nearest"
      ? nearest()
      : ((stood && samePoints(stood, points)) ??
        liveSeats(problemOf(over, purpose), nearest, stood));
  const moves = movesTo(ids, points, pointOf);
  const pointOfId = new Map(ids.map((id, i) => [id, pointOf[i]]));
  const shownId = (id: number) => {
    const j = pointOfId.get(id);
    return j === undefined ? id : provisionalId(j);
  };
  const realId = (id: number) => (id < 0 ? moves[provisionalIndex(id)].system : id);
  const shownAt = (id: number): Pt => (id < 0 ? points[provisionalIndex(id)] : at(id));

  const keep = purpose.lanes === "keep";
  const removable = keep ? [] : purpose.alsoOuter ? [...inner, ...outer] : inner;
  const removableSet = pairSet(removable);
  const kept = [...inner, ...outer].filter(([a, b]) => !removableSet.has(a, b));
  const keptSet = pairSet(kept);
  const keptShown = kept.map(([a, b]) => pairOf(shownId(a), shownId(b)));
  const segment = ([a, b]: Pair): Segment<MeshPoint> => ({
    a: { id: a, ...shownAt(a) },
    b: { id: b, ...shownAt(b) },
  });

  let laidPairs: Pair[] = [];
  if (purpose.lanes === "rebuild") {
    const withLanes = { ...laid, lanes: pending.lanes };
    const around = {
      ...shapeGround,
      placement: new FollowGround(others.ground, keptShown.map(segment)),
    };
    laidPairs = shapePlacement(withLanes, around, options).pairs.filter(([a, b]) => {
      const [x, y] = [realId(a), realId(b)];
      return !keptSet.has(x, y) && !prevented(systems, x, y);
    });
  }
  const laidReal = pairSet(laidPairs.map(([a, b]) => pairOf(realId(a), realId(b))));
  const cut = removable.filter(([a, b]) => !laidReal.has(a, b));
  const added = laidReal.sorted().filter(([a, b]) => !removableSet.has(a, b));
  const keptAgain = removable.filter(([a, b]) => laidReal.has(a, b));

  const shown = pairSet(laidPairs);
  for (const [a, b] of [...kept, ...keptAgain]) shown.add(shownId(a), shownId(b));
  const segments = new PairMap<Segment<MeshPoint>>();
  const lanes = new SegmentIndex();
  for (const pair of shown.values()) {
    const s = segment(pair);
    segments.set(...pair, s);
    lanes.add(s.a, s.b);
  }
  const moved = new PointGrid(SEGMENT_CELL);
  for (const p of points) moved.add(p);
  const after = { others, moved, lanes };
  const crossing = keptShown.filter(([a, b]) => {
    const s = segments.get(a, b)!;
    return runsInto(s.a, s.b, after);
  });

  return {
    ...placed,
    pairs: shown.sorted(),
    arranged: { count: n, moves, cut, added, crossing: crossing.sort(comparePairs), refusal: null },
  };
}
