import type { SystemNode } from "../../generated/SystemNode";
import type { MeshPoint } from "../geometry/mesh";
import { PairSet, type Pair } from "../geometry/pairs";
import type { SegmentIndex } from "../geometry/segments";
import type { Symmetry } from "../geometry/symmetry";
import { PlacementGround } from "../placement/ground";
import { laneIndex } from "../placement/lanes";
import { SpatialGrid } from "../spatialGrid";
import type { SeatProblem } from "./seating";

const SYMMETRY_OFF: Symmetry = { kind: "off" };

/** The galaxy without the selection, which the shape is laid into, and what is read of the two. */
export interface Others {
  systems: ReadonlyMap<number, SystemNode>;
  ground: PlacementGround;
  /** Their lanes, which a kept lane must not run into, also as pairs. */
  lanes: SegmentIndex<MeshPoint>;
  pairs: readonly Pair[];
  /** The lanes between the selection's systems, and those out to others. */
  inner: readonly Pair[];
  outer: readonly Pair[];
  /** The same for a seating, by place in the selection, and what stays where it is. */
  seats: Pick<SeatProblem, "inner" | "outer" | "territory" | "fixedLanes" | "fixedSystems">;
}

/** The last `Others` built, kept while the galaxy and the selection are the same. */
let othersCache: { systems: ReadonlyMap<number, SystemNode>; key: string; others: Others } | null =
  null;

/** The galaxy without `ids`, built again only when the systems or the selection change. */
export function othersOf(systems: ReadonlyMap<number, SystemNode>, ids: readonly number[]): Others {
  const key = ids.join(",");
  if (othersCache?.systems === systems && othersCache.key === key) return othersCache.others;
  const indexOf = new Map(ids.map((id, i) => [id, i]));
  const kept = new Map([...systems].filter(([id]) => !indexOf.has(id)));
  const grid = new SpatialGrid();
  grid.build(kept.values());
  const lanes = laneIndex(kept);
  const { inner, outer } = lanesOf(systems, new Set(ids));
  const others: Others = {
    systems: kept,
    ground: new PlacementGround(kept, grid, SYMMETRY_OFF),
    lanes,
    pairs: pairsAmong(kept),
    inner,
    outer,
    seats: {
      inner: inner.map(([a, b]) => [indexOf.get(a)!, indexOf.get(b)!] as const),
      outer: outer.map(([a, b]) => {
        const [mine, other] = indexOf.has(a) ? [a, b] : [b, a];
        return [indexOf.get(mine)!, kept.get(other)!] as const;
      }),
      territory: territoryOf(systems, ids),
      fixedLanes: lanes.all(),
      fixedSystems: [...kept.values()],
    },
  };
  othersCache = { systems, key, others };
  return others;
}

/** How near two systems of one empire stand for its territory to join them, in game units. */
const TERRITORY_REACH = 60;

/** The pairs of `ids`, by index, that stand side by side in one empire's territory. */
function territoryOf(
  systems: ReadonlyMap<number, SystemNode>,
  ids: readonly number[],
): [number, number][] {
  const owned = new Map<number, number[]>();
  ids.forEach((id, i) => {
    const owner = systems.get(id)!.owner;
    if (owner === null) return;
    const list = owned.get(owner);
    if (list) list.push(i);
    else owned.set(owner, [i]);
  });
  const pairs: [number, number][] = [];
  for (const list of owned.values()) {
    list.forEach((i, k) => {
      const a = systems.get(ids[i])!;
      for (const j of list.slice(k + 1)) {
        const b = systems.get(ids[j])!;
        if (Math.hypot(a.x - b.x, a.y - b.y) <= TERRITORY_REACH) pairs.push([i, j]);
      }
    });
  }
  return pairs;
}

/** The lanes between systems that aren't selected. */
function pairsAmong(systems: ReadonlyMap<number, SystemNode>): Pair[] {
  const pairs = new PairSet();
  for (const [id, { lanes }] of systems) {
    for (const { to } of lanes) if (systems.has(to)) pairs.add(id, to);
  }
  return [...pairs.values()];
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
