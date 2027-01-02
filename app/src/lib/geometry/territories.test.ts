import { describe, expect, it } from "vitest";
import type { SystemNode } from "../../generated/SystemNode";
import { name, systemNode } from "../../test/builders";
import { Territories, type BandWidths, type Shape } from "./territories";
import { scanPiece } from "./labelFit";
import { seatOf } from "./seat";
import { buildGalaxy, countryRegions, PARAMS } from "./territory.fixture";

const NEAR: BandWidths = { band: 1.6, seam: 0.4 };
const FAR: BandWidths = { band: 5.9, seam: 5.9 / 4 };
const BORDERED = [10, 20, 30];
/** About 180 systems, a sixth of the bench galaxy. */
const SMALL_GALAXY_RADIUS = 210;

const system = (id: number, x: number, y: number, owner: number | null): SystemNode =>
  systemNode({ id, name: name(`NAME_${id}`), x, y, owner });

/** Country 10 holds 1 and 4, country 20 holds 2, and country 30 holds 3, well out of reach. */
function galaxy(): SystemNode[] {
  return [system(1, 0, 0, 10), system(4, 40, 0, 10), system(2, 300, 0, 20), system(3, 0, 600, 30)];
}

function direct(systems: SystemNode[], bordered = BORDERED): Map<number, Shape> {
  const shapes = new Map<number, Shape>();
  for (const [id, region] of countryRegions(systems, PARAMS, new Set(bordered))) {
    const seats = region.map((polygon) => seatOf(polygon)!);
    shapes.set(id, { outline: region, seats, band: [], seam: [], inner: [] });
  }
  return shapes;
}

function dist2(a: { x: number; y: number }, b: { x: number; y: number }): number {
  return (a.x - b.x) ** 2 + (a.y - b.y) ** 2;
}

describe("Territories", () => {
  it("resets to every bordered country's outline and its pieces' seats", () => {
    const shapes = new Territories().reset(galaxy(), PARAMS, BORDERED);
    expect([...shapes.keys()].sort()).toEqual([10, 20, 30]);
    expect(shapes).toEqual(direct(galaxy()));
  });

  it("applies a move to the countries it reaches and leaves the far one alone", () => {
    const territories = new Territories();
    territories.reset(galaxy(), PARAMS, BORDERED);
    const moved = system(4, 260, 0, 10);
    const { shapes, removed } = territories.apply([moved], []);
    expect([...shapes.keys()].sort()).toEqual([10, 20]);
    expect(removed).toEqual([]);
    const fresh = direct(galaxy().map((s) => (s.id === 4 ? moved : s)));
    expect(shapes.get(10)).toEqual(fresh.get(10));
    expect(shapes.get(20)).toEqual(fresh.get(20));
  });

  it("reports a country whose last system was removed and nothing else", () => {
    const territories = new Territories();
    territories.reset(galaxy(), PARAMS, BORDERED);
    const { shapes, removed } = territories.apply([], [2]);
    expect(shapes.size).toBe(0);
    expect(removed).toEqual([20]);
  });

  it("matches a banded rebuild after moves, a removal, a change of owner and new widths", () => {
    const { systems, sizes } = buildGalaxy(SMALL_GALAXY_RADIUS);
    const bordered = sizes.map((s) => s.country);
    const [largest, second] = [sizes[0].country, sizes[1].country];
    const own = systems.filter((s) => s.owner === largest);
    const foreign = systems.filter((s) => s.owner !== largest);
    const nearestOf = (s: SystemNode, among: SystemNode[]): SystemNode =>
      among.reduce((best, f) => (dist2(f, s) < dist2(best, s) ? f : best));

    const territories = new Territories();
    const latest = territories.reset(systems, PARAMS, bordered, NEAR);
    let galaxy = systems;
    const step = (changed: SystemNode[], removed: number[]): void => {
      galaxy = galaxy
        .filter((s) => !removed.includes(s.id))
        .map((s) => changed.find((c) => c.id === s.id) ?? s);
      const { shapes, removed: emptied } = territories.apply(changed, removed);
      for (const [id, shape] of shapes) latest.set(id, shape);
      for (const id of emptied) latest.delete(id);
    };

    const inside = own[0];
    step([{ ...inside, x: inside.x + 20 }], []);
    const crossing = own[Math.floor(own.length / 2)];
    const across = nearestOf(crossing, foreign);
    const crossed = { ...crossing, x: 2 * across.x - crossing.x, y: 2 * across.y - crossing.y };
    const others = galaxy.filter((s) => s.id !== crossing.id);
    expect(nearestOf(crossed, others).owner, "the move lands in another country").not.toBe(largest);
    step([crossed], []);
    step([], [own[own.length - 1].id]);
    for (const [id, banding] of territories.band(FAR)) Object.assign(latest.get(id)!, banding);
    const defector = systems.find((s) => s.owner === second) as SystemNode;
    step([{ ...defector, owner: largest }], []);

    expect(latest.get(largest)!.band.length).toBeGreaterThan(0);
    expect([...latest].sort(([a], [b]) => a - b)).toEqual(
      [...new Territories().reset(galaxy, PARAMS, bordered, FAR)].sort(([a], [b]) => a - b),
    );
  }, 20_000);

  it("outlines each group in a field of its own, so groups that share a system overlap", () => {
    const systems = galaxy();
    const outlines = new Territories().regions(systems, PARAMS, [
      [7, [1, 4]],
      [8, [4, 2]],
      [9, []],
    ]);

    expect([...outlines.keys()]).toEqual([7, 8]);
    for (const [key, ids] of [
      [7, [1, 4]],
      [8, [4, 2]],
    ] as const) {
      const alone = systems.map((s) => ({
        ...s,
        owner: ids.some((id) => id === s.id) ? key : null,
      }));
      const { outline } = direct(alone, [key]).get(key)!;
      const scans = outline.map((polygon) => scanPiece(polygon));
      expect(outlines.get(key)).toEqual({ outline, scans });
    }
  });

  it("answers an apply before any reset with nothing", () => {
    const { shapes, removed } = new Territories().apply([system(1, 0, 0, 10)], [2]);
    expect(shapes.size).toBe(0);
    expect(removed).toEqual([]);
  });
});
