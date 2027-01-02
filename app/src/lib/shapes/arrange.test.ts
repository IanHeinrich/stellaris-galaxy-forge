import { describe, expect, it } from "vitest";
import type { SystemNode } from "../../generated/SystemNode";
import { node } from "../../store/fixture";
import type { Fill, PendingShape } from "./types";
import { arrangement, nearestFree, seatsToSettle } from "./arrange";
import { NO_EXTRAS } from "./extras";
import { PLACEMENT_RULES } from "../placement/rules";
import { systemsInside } from "./erase";
import { settledSeats } from "./seating";
import { SHAPE_SPECS } from "./specs";
import { seeded } from "../random";
import { UnionFind } from "../geometry/unionFind";

const EXTENT = { shape: "square", half: 500 } as const;

/** `n` systems in a loose cluster about the origin, none joined. */
function cluster(n: number): Map<number, SystemNode> {
  const systems = new Map<number, SystemNode>();
  for (let i = 0; i < n; i++) {
    const a = i * 2.4;
    systems.set(i, node(i, "", Math.cos(a) * i, Math.sin(a) * i, "sc_g", []));
  }
  return systems;
}

function arranging(ids: number[], fill: Fill): PendingShape & { purpose: { kind: "arrange" } } {
  return {
    purpose: { kind: "arrange", ids, lanes: "keep", alsoOuter: false, swap: false, together: true },
    shape: { ...SHAPE_SPECS.circle.initial, centre: { x: 0, y: 0 }, radius: 200 },
    fill,
    lanes: { follow: false, mode: "off", islands: false },
    extras: NO_EXTRAS,
    skipNear: false,
    seed: 3,
    stars: { kind: "random" },
  };
}

describe("arranging", () => {
  it("lays exactly one point per system, whatever the fill, and moves each system once", () => {
    const fills: Fill[] = [
      { kind: "outline", count: 24 },
      { kind: "scattered", spacing: 25, edge: true },
      { kind: "scattered", spacing: 25, edge: false },
      { kind: "grid", spacing: 25, edge: false, lattice: "square" },
      { kind: "grid", spacing: 25, edge: false, lattice: "hex" },
    ];
    for (const n of [2, 7, 30, 97]) {
      const systems = cluster(n);
      const ids = [...systems.keys()];
      for (const fill of fills) {
        const preview = arrangement(arranging(ids, fill), {
          systems,
          extent: EXTENT,
          rules: PLACEMENT_RULES.statements,
          symmetry: { kind: "off" },
          laneDensity: 0.5,
        });
        expect(preview.arranged!.refusal, `${fill.kind} of ${n}`).toBeNull();
        expect(preview.points, `${fill.kind} of ${n}`).toHaveLength(n);
        expect(new Set(preview.arranged!.moves.map((m) => m.system)).size).toBe(n);
      }
    }
  });

  it("takes pairs in the order a full sort of every pair gives, without sorting them all", () => {
    let seed = 3;
    const rnd = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
    const cloud = (n: number) =>
      Array.from({ length: n }, () => ({ x: rnd() * 100, y: rnd() * 100 }));
    for (const n of [5, 60, 300]) {
      const from = cloud(n);
      const to = cloud(n);
      const pairs = from.flatMap((p, i) =>
        to.map((q, j) => [Math.round(Math.hypot(p.x - q.x, p.y - q.y) * 1024), j, i]),
      );
      pairs.sort((a, b) => a[0] - b[0] || a[1] - b[1] || a[2] - b[2]);
      const want = new Array<number>(n).fill(-1);
      const taken = new Set<number>();
      for (const [, j, i] of pairs) {
        if (want[i] !== -1 || taken.has(j)) continue;
        want[i] = j;
        taken.add(j);
      }
      expect(nearestFree(from, to)).toEqual(want);
    }
  });

  it("finds the same points in a crowd, on a line, on one spot and from far away", () => {
    const r = seeded(6);
    const spots: Array<() => { x: number; y: number }> = [
      () => ({ x: r() * 5, y: r() * 900 }),
      () => ({ x: r() * 400, y: 7 }),
      () => ({ x: 3, y: 3 }),
      () => ({ x: Math.round(r() * 9) * 20, y: Math.round(r() * 9) * 20 }),
      () => (r() < 0.9 ? { x: r() * 10, y: r() * 10 } : { x: r() * 1000, y: r() * 1000 }),
    ];
    for (const spot of spots) {
      const to = Array.from({ length: 150 }, spot);
      const from = Array.from({ length: 150 }, () => ({ x: r() * 2000 - 1000, y: r() * 600 }));
      const pairs = from.flatMap((f, i) =>
        to.map((p, j) => ({ i, j, d: Math.round(Math.hypot(f.x - p.x, f.y - p.y) * 1024) })),
      );
      pairs.sort((a, b) => a.d - b.d || a.j - b.j || a.i - b.i);
      const want = new Array<number>(from.length).fill(-1);
      const taken = new Set<number>();
      for (const { i, j } of pairs) {
        if (want[i] !== -1 || taken.has(j)) continue;
        want[i] = j;
        taken.add(j);
      }
      expect(nearestFree(from, to)).toEqual(want);
    }
  });

  it("takes the nearest pair first, then the nearest of what is left", () => {
    const from = [
      { x: 0, y: 0 },
      { x: 1, y: 0 },
    ];
    const to = [
      { x: 1.2, y: 0 },
      { x: -5, y: 0 },
    ];
    expect(nearestFree(from, to)).toEqual([1, 0]);
  });
});

describe("erasing with a shape", () => {
  it("takes the systems inside it, special ones only when asked, and a line takes none", () => {
    const systems = [
      node(1, "", 0, 0, "sc_g", [], { initializer: "" }),
      node(2, "", 5, 0, "sc_g", []),
      node(3, "", 50, 0, "sc_g", [], { initializer: "" }),
    ];
    const circle = { ...SHAPE_SPECS.circle.initial, centre: { x: 0, y: 0 }, radius: 10 };
    expect(systemsInside(circle, systems, false).map((s) => s.id)).toEqual([1]);
    expect(systemsInside(circle, systems, true).map((s) => s.id)).toEqual([1, 2]);
    const line = { kind: "line" as const, a: { x: -10, y: 0 }, b: { x: 60, y: 0 } };
    expect(systemsInside(line, systems, true)).toEqual([]);
  });
});

describe("arranging into a spiral", () => {
  it("lays one point per system, leaving out the band, rings and centre system an add would lay", () => {
    const systems = cluster(7);
    const ids = [...systems.keys()];
    const preview = arrangement(
      {
        ...arranging(ids, { kind: "outline", count: 24 }),
        shape: SHAPE_SPECS.spiral.initial,
        lanes: { follow: true, mode: "off", islands: false },
        extras: { ...NO_EXTRAS, band: 3, rings: 2, centre: "spokes" },
      },
      {
        systems,
        extent: EXTENT,
        rules: PLACEMENT_RULES.statements,
        symmetry: { kind: "off" },
        laneDensity: 0.5,
      },
    );
    expect(preview.arranged!.refusal).toBeNull();
    expect(preview.points).toHaveLength(7);
  });
});

/** 90 systems scattered over a square, joined at random, with an empire round each of six of them. */
function empires(seed: number, owned: boolean): Map<number, SystemNode> {
  const r = seeded(seed);
  const at = Array.from({ length: 90 }, (_, i) => ({
    x: (i % 10) * 40 - 180 + r() * 20,
    y: Math.floor(i / 10) * 40 - 160 + r() * 20,
  }));
  const lanes = at.map((): [number, number][] => []);
  for (let k = 0; k < 110; k++) {
    const a = Math.floor(r() * 90);
    const b = r() < 0.5 ? (a + 1) % 90 : (a + 10) % 90;
    if (lanes[a].some(([to]) => to === b)) continue;
    lanes[a].push([b, 1]);
    lanes[b].push([a, 1]);
  }
  const ownerOf = (i: number) => {
    const [column, row] = [i % 10, Math.floor(i / 10)];
    return column % 4 < 2 && row % 5 < 3 ? Math.floor(column / 4) * 2 + Math.floor(row / 5) : null;
  };
  return new Map(
    at.map(({ x, y }, i) => [
      i,
      { ...node(i, "", x, y, "sc_g", lanes[i]), owner: owned ? ownerOf(i) : null },
    ]),
  );
}

/** How many more pieces the empires of `systems` stand in on a hollow circle than they need. */
function splits(systems: Map<number, SystemNode>, owners: Map<number, SystemNode>): number {
  const pending = arranging([...systems.keys()], { kind: "scattered", spacing: 20, edge: true });
  const ring = { ...pending, shape: { ...SHAPE_SPECS.circle.initial, radius: 260, hollow: 50 } };
  const ground = {
    systems,
    extent: EXTENT,
    rules: PLACEMENT_RULES.rolled,
    symmetry: { kind: "off" },
    laneDensity: 1,
  } as const;
  const { ids, request } = seatsToSettle(ring, ground, undefined)!;
  const { points } = request.problem;
  const seats = settledSeats(request.problem, request.nearest);
  const step = Math.sqrt((Math.PI * 260 ** 2 * 0.75) / points.length);
  const ownerAt = ids.map((id) => owners.get(id)!.owner);
  let extra = 0;
  for (const owner of new Set(ownerAt)) {
    if (owner === null) continue;
    const list = ownerAt.flatMap((o, i) => (o === owner ? [i] : []));
    const pieces = new UnionFind(list.length);
    list.forEach((i, k) => {
      list.forEach((j, l) => {
        const [a, b] = [points[seats[i]], points[seats[j]]];
        if (Math.hypot(a.x - b.x, a.y - b.y) < 1.6 * step) pieces.union(k, l);
      });
    });
    extra += pieces.components - 1;
  }
  return extra;
}

it("splits empires far less than their lanes alone would", () => {
  const total = (owned: boolean) =>
    [1, 3, 5].reduce((sum, seed) => sum + splits(empires(seed, owned), empires(seed, true)), 0);
  expect(total(true)).toBeLessThan(total(false) / 5);
});
