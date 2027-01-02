import { describe, expect, it } from "vitest";

import { GALAXY_REACH } from "../../generated/constants";
import { seeded } from "../../lib/random";
import { centreOf, specOf } from "../../lib/shapes/specs";
import type { FillChoice, ShapeKind } from "../../lib/shapes/types";
import { SpatialGrid } from "../../lib/spatialGrid";
import { openFixtureSave, openFixtureScenario } from "../editorFixture";
import { node } from "../fixture";
import { useGalaxyStore } from "../galaxyStore";
import { useToolStore } from "../toolStore";
import { shapePreview } from "./shapePreview";

const RADIUS = 497;
const tools = () => useToolStore.getState();
const refusal = () => shapePreview()!.arranged!.refusal;
const size = () => specOf(tools().pendingShape!.shape).size(tools().pendingShape!.shape);

/** Puts `n` systems no nearer than 11 to each other in the open document, out to `reach` from the middle. */
function scatter(n: number, reach: number): number[] {
  const r = seeded(4);
  const at: Array<{ x: number; y: number }> = [];
  while (at.length < n) {
    const p = { x: (r() * 2 - 1) * reach, y: (r() * 2 - 1) * reach };
    if (Math.hypot(p.x, p.y) > reach) continue;
    if (at.every((q) => Math.hypot(p.x - q.x, p.y - q.y) >= 11)) at.push(p);
  }
  const systems = new Map(at.map((p, id) => [id, node(id, "", p.x, p.y, "sc_g", [])]));
  const grid = new SpatialGrid();
  grid.build(systems.values());
  const galaxy = { ...useGalaxyStore.getState().galaxy!, galaxy_radius: RADIUS };
  useGalaxyStore.setState({ systems, grid, galaxy });
  return [...systems.keys()];
}

const FILLED: Array<[ShapeKind, FillChoice]> = [
  ["circle", "hex"],
  ["circle", "square"],
  ["circle", "scattered"],
  ["star", "scattered"],
  ["polygon", "hex"],
];

/** Starts an Arrange that opens as `kind` filled by `fill`. */
function open(ids: number[], kind: ShapeKind, fill: FillChoice, at: { x: number; y: number }) {
  tools().startArrange(ids, at);
  tools().setShapeKind(kind);
  tools().setFillChoice(fill);
  tools().dropShape();
  expect(tools().startArrange(ids, at)).toBe(true);
  expect(tools().pendingShape!.shape.kind).toBe(kind);
}

describe.each([
  ["save", openFixtureSave],
  ["scenario", openFixtureScenario],
])("arranging a whole galaxy in a %s", (_, openDocument) => {
  it.each(FILLED)("opens a %s filled %s on the map, with room for all", async (kind, fill) => {
    await openDocument();
    const ids = scatter(597, RADIUS);
    open(ids, kind, fill, { x: 102, y: -12 });
    expect(refusal()).toBeNull();
    expect(size()).toBeLessThan(1.1 * RADIUS);
  });
});

describe("arranging in a save", () => {
  it("grows a fill as far as a tight cluster needs, and no farther than it must", async () => {
    await openFixtureSave();
    const ids = scatter(40, 45);
    for (const [kind, fill] of FILLED) {
      open(ids, kind, fill, { x: 60, y: 0 });
      expect(refusal(), `${kind} ${fill}`).toBeNull();
      expect(size(), `${kind} ${fill}`).toBeLessThan(130);
    }
  });

  it("says a fill's points are past the edge, rather than that the shape is too small", async () => {
    await openFixtureSave();
    const ids = scatter(597, RADIUS);
    open(ids, "circle", "hex", { x: 0, y: 0 });
    tools().scaleShape(3);
    const fit = shapePreview()!.points.length;
    expect(refusal()).toBe(
      `Only ${fit} of 597 systems fit: ${597 - fit} past the edge. Move or resize the shape.`,
    );
  });

  it("moves the centre in from where it was asked for, only as far as the map's edge needs", async () => {
    await openFixtureSave();
    const ids = scatter(597, RADIUS);
    open(ids, "circle", "hex", { x: RADIUS, y: 0 });
    expect(refusal()).toBeNull();
    const { x, y } = centreOf(tools().pendingShape!.shape);
    expect(y).toBeCloseTo(0);
    expect(x + size()).toBeCloseTo(RADIUS * GALAXY_REACH - 1);

    open(ids.slice(0, 5), "circle", "hex", { x: 100, y: 50 });
    expect(centreOf(tools().pendingShape!.shape)).toEqual({ x: 100, y: 50 });
  });

  it("grows an outline no larger than the map, even when too many systems go round it", async () => {
    await openFixtureSave();
    const ids = scatter(597, RADIUS);
    open(ids, "circle", "outline", { x: 0, y: 0 });
    expect(size()).toBeLessThanOrEqual(RADIUS * GALAXY_REACH);
    expect(refusal()).toMatch(/^Only \d+ of 597 systems fit: \d+ too close to each other\./);
  });
});
