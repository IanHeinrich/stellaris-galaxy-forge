import { describe, expect, it } from "vitest";
import type { SystemNode } from "../../generated/SystemNode";
import { node } from "../../store/fixture";
import { onInside, overlapping } from "../geometry/laneTouch";
import { pairKey, pairOf, type Pair } from "../geometry/pairs";
import { segmentsCross } from "../geometry/segments";
import { UnionFind } from "../geometry/unionFind";
import { PLACEMENT_RULES } from "../placement/rules";
import { seeded } from "../random";
import { arrangement } from "./arrange";
import { NO_EXTRAS } from "./extras";
import { SHAPE_SPECS } from "./specs";
import type { Shape } from "./types";

const COUNT = 80;
/** Joined to nothing. */
const ALONE = 79;

/** Systems scattered over a square, each joined to a few near it, the last to none. */
function galaxy(seed: number): Map<number, SystemNode> {
  const r = seeded(seed);
  const at = Array.from({ length: COUNT }, () => ({ x: r() * 400 - 200, y: r() * 400 - 200 }));
  const lanes = at.map((): [number, number][] => []);
  at.slice(0, ALONE).forEach((p, a) => {
    const near = at
      .slice(0, ALONE)
      .map((q, b) => ({ b, d: Math.hypot(p.x - q.x, p.y - q.y) }))
      .filter(({ b }) => b !== a && !lanes[a].some(([to]) => to === b))
      .sort((p, q) => p.d - q.d);
    for (const { b } of near.slice(0, 2)) {
      lanes[a].push([b, 1]);
      lanes[b].push([a, 1]);
    }
  });
  return new Map(at.map(({ x, y }, i) => [i, node(i, "", x, y, "sc_g", lanes[i])]));
}

/** `systems` with `ids` of them arranged in a star, and the lanes and places they end up with. */
function starred(
  systems: Map<number, SystemNode>,
  ids: number[],
  swap: boolean,
  shape: Shape = { ...SHAPE_SPECS.star.initial, centre: { x: 0, y: 0 }, radius: 420 },
) {
  const { arranged } = arrangement(
    {
      purpose: { kind: "arrange", ids, lanes: "keep", alsoOuter: false, swap, together: true },
      shape,
      fill: { kind: "scattered", spacing: 20, edge: true },
      lanes: { follow: false, mode: "off", islands: false },
      extras: NO_EXTRAS,
      skipNear: false,
      seed: 3,
      stars: { kind: "random" },
    },
    {
      systems,
      extent: { shape: "square", half: 500 },
      rules: PLACEMENT_RULES.rolled,
      symmetry: { kind: "off" },
      laneDensity: 1,
    },
    { by: "links" },
  );
  const { cut, added, moves, crossing, refusal } = arranged!;
  expect(refusal).toBeNull();
  const before = new Map<string, Pair>();
  for (const [id, s] of systems)
    for (const { to } of s.lanes) before.set(pairKey(id, to), pairOf(id, to));
  const after = new Map(before);
  for (const [a, b] of cut) expect(after.delete(pairKey(a, b))).toBe(true);
  for (const [a, b] of added) {
    expect(before.has(pairKey(a, b))).toBe(false);
    after.set(pairKey(a, b), [a, b]);
  }
  const at = new Map([...systems].map(([id, { x, y }]) => [id, { x, y }]));
  for (const { system, x, y } of moves) at.set(system, { x, y });
  return { cut, added, crossing, at, before: [...before.values()], after: [...after.values()] };
}

/** How many pairs of `lanes` cross or lie along each other, and lanes pass through a system. */
function conflicts({ at, after }: ReturnType<typeof starred>): number {
  const ends = after.map(([a, b]) => [at.get(a)!, at.get(b)!] as const);
  let n = 0;
  ends.forEach(([a, b], i) => {
    for (const [c, d] of ends.slice(i + 1))
      if (segmentsCross(a, b, c, d) || overlapping(a, b, c, d)) n++;
    for (const p of at.values()) if (onInside(p, a, b)) n++;
  });
  return n;
}

/** Which systems reach each other over `lanes`, as each system's lowest reachable id. */
function reach(lanes: readonly Pair[]): number[] {
  const parts = new UnionFind(COUNT);
  for (const [a, b] of lanes) parts.union(a, b);
  const roots = Array.from({ length: COUNT }, (_, i) => parts.find(i));
  return roots.map((root) => roots.indexOf(root));
}

const ALL = Array.from({ length: COUNT }, (_, i) => i);

describe("swapping lanes that would cross", () => {
  it("leaves none crossing, keeps most lanes and parts nothing", () => {
    for (const seed of [1, 2, 3]) {
      const kept = starred(galaxy(seed), ALL, false);
      expect(kept.cut).toEqual([]);
      expect(conflicts(kept)).toBeGreaterThan(5);
      const swapped = starred(galaxy(seed), ALL, true);
      expect(swapped.crossing).toEqual([]);
      expect(conflicts(swapped)).toBe(0);
      expect(swapped.cut.length).toBeLessThan(kept.before.length / 3);
      expect(swapped.added.length).toBeLessThanOrEqual(swapped.cut.length);
      expect(reach(swapped.after)).toEqual(reach(swapped.before));
    }
  });

  it("leaves none over the hollow of a ring", () => {
    const radius = 420;
    const ring = { ...SHAPE_SPECS.circle.initial, centre: { x: 0, y: 0 }, radius, hollow: 60 };
    /** How many lanes pass through the middle half of the hollow. */
    const over = ({ at, after }: ReturnType<typeof starred>) =>
      after.filter(([a, b]) => {
        const [p, q] = [at.get(a)!, at.get(b)!];
        return Array.from({ length: 99 }, (_, k) => (k + 1) / 100).some(
          (f) => Math.hypot(p.x + (q.x - p.x) * f, p.y + (q.y - p.y) * f) < radius * 0.3,
        );
      }).length;
    let kept = 0;
    for (const seed of [1, 2, 3]) {
      kept += over(starred(galaxy(seed), ALL, false, ring));
      const swapped = starred(galaxy(seed), ALL, true, ring);
      expect(over(swapped)).toBe(0);
      expect(conflicts(swapped)).toBe(0);
      expect(reach(swapped.after)).toEqual(reach(swapped.before));
    }
    expect(kept).toBeGreaterThan(0);
  });

  it("holds the same lanes while the shape moves", () => {
    const systems = galaxy(5);
    const by = (x: number) => ({ ...SHAPE_SPECS.star.initial, centre: { x, y: 0 }, radius: 420 });
    const first = starred(systems, ALL, true, by(0));
    for (const x of [1, 9, 30]) {
      const { cut, added, crossing } = starred(systems, ALL, true, by(x));
      expect({ cut, added, crossing }).toEqual({
        cut: first.cut,
        added: first.added,
        crossing: [],
      });
    }
  });

  it("changes only lanes between the selected systems, and lays none that is kept from", () => {
    const systems = galaxy(4);
    const ids = ALL.filter((i) => i % 2 === 0);
    const free = starred(systems, ids, true);
    expect(free.cut.length).toBeGreaterThan(0);
    for (const lane of [...free.cut, ...free.added])
      expect(lane.every((id) => ids.includes(id))).toBe(true);
    expect(reach(free.after)).toEqual(reach(free.before));
    const [a, b] = free.added[0];
    systems.set(a, { ...systems.get(a)!, prevented: [b] });
    expect(starred(systems, ids, true).added).not.toContainEqual([a, b]);
  });
});
