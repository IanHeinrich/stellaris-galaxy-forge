import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../api/ipc");
vi.mock("../../api/gamedata", () => import("../../test/textures"));

import { type Container, type Graphics, Texture } from "pixi.js";
import type { FleetSummary } from "../../generated/FleetSummary";
import { SAVE_GEOMETRY } from "../../lib/details/saveGeometry";
import { SAVE_X_SIGN } from "../../lib/geometry/geometry";
import { ownerColor } from "../../lib/visual/ownerColors";
import { setTextureDecoder } from "../../lib/visual/textures";
import {
  byId,
  countryNode,
  fleetSummary,
  placedNode,
  starbaseSummary,
  systemDetails,
} from "../../test/builders";
import { textureFetch } from "../../test/textures";
import { until } from "../../test/wait";
import { Camera } from "../Camera";
import { systemContext, type SystemContext } from "./context";
import { save, sources, STARPORT, withStructures } from "./contextFixture";
import { drawOps, plateTexts, stubTextMeasurement, strokes } from "./drawFixture";
import { EARTH, MARS, SUN, SYSTEM, viewport } from "./fixture";
import { drawnPoint } from "./geometry";
import { part, resetTextures, sprite } from "./layers/bodiesFixture";
import { LabelsLayer } from "./layers/LabelsLayer";
import { StructuresLayer } from "./layers/StructuresLayer";
import { pickTarget } from "./picking";
import { NO_SOURCES, placeIn, type SystemSources } from "./sources";
import { GUARDIAN_ICON_PX, STRUCTURE_ICON_PX } from "./structures";

stubTextMeasurement();
beforeEach(resetTextures);
afterEach(resetTextures);

const OWNER = countryNode({ id: 3 });
const SHIP_SIZES = new Map(
  [
    { key: "corvette", icon: "ship_size_military_1" },
    { key: "ether_drake", icon: "ship_size_space_monster" },
  ].map((view) => [view.key, view]),
);

const PATROL = fleetSummary({
  id: 20,
  name_key: "Patrol",
  owner: OWNER.id,
  at: [-60, 40],
  ship_sizes: [{ key: "corvette", count: 3 }],
});
const DRAKE = fleetSummary({
  id: 21,
  name_key: "Ether Drake",
  boss: true,
  at: [40, -90],
  ship_sizes: [{ key: "ether_drake", count: 1 }],
});

function withFleets(fleets: FleetSummary[], over: Partial<SystemSources> = {}): SystemContext {
  const ctx = save([SUN, EARTH, MARS], { geometry: SAVE_GEOMETRY });
  return systemContext({
    ...ctx,
    details: { ...ctx.details!, fleets_present: fleets },
    countries: new Map([[OWNER.id, OWNER]]),
    shipSizes: SHIP_SIZES,
    ...over,
  });
}

const fleetsOf = (ctx: SystemContext) => ctx.structures.filter((s) => s.kind === "fleet");

describe("the fleets a system shows", () => {
  it("stand at their points with their icon and their owner's colour, a guardian larger", () => {
    const [patrol, drake] = fleetsOf(withFleets([PATROL, DRAKE]));
    expect(patrol).toMatchObject({
      id: PATROL.id,
      x: -60,
      y: 40,
      iconKeys: ["sprite:GFX_ship_size_military_1"],
      iconPx: STRUCTURE_ICON_PX,
      swatch: ownerColor(OWNER, 0, new Map()),
      named: false,
    });
    expect(drake).toMatchObject({
      id: DRAKE.id,
      iconKeys: ["sprite:GFX_ship_size_space_monster"],
      iconPx: GUARDIAN_ICON_PX,
      swatch: null,
      named: true,
    });
  });

  it("leave out a station but a guardian that is one, and a fleet with no point here", () => {
    const starbase = starbaseSummary({ level: STARPORT.key, at: [30, 30] });
    const ctx = withStructures(
      withFleets([
        fleetSummary({ id: 1, station: true, at: [30, 30] }),
        fleetSummary({ id: 2, station: true, boss: true, at: [21, -12] }),
        fleetSummary({ id: 3 }),
      ]),
      [],
      { levels: [STARPORT], stations: [starbase] },
    );
    expect(ctx.structures.map((s) => [s.kind, s.id])).toEqual([
      ["starbase", starbase.id],
      ["fleet", 2],
    ]);
  });

  it("go with their switch", () => {
    const off = { ...sources.sceneLayers, megastructures: false };
    expect(withFleets([PATROL], { sceneLayers: off }).structures).toEqual([]);
  });

  it("go with the body they orbit while a drag moves it", () => {
    const [x, y] = [MARS.layout!.at![0] + 10, MARS.layout!.at![1] + 10];
    const ctx = withFleets([{ ...PATROL, at: [x, y], orbits: MARS.id }, DRAKE]);
    const override = SAVE_GEOMETRY.preview(
      { kind: "move", system: SYSTEM, body: MARS.id, radius: 200, angle: 0 },
      ctx,
    );
    const moved = systemContext(ctx, { override, marks: null });
    const mars = moved.bodyById.get(MARS.id)!.placement;
    const [patrol, drake] = fleetsOf(moved);
    expect(patrol.x).toBeCloseTo(mars.x + 10);
    expect(patrol.y).toBeCloseTo(mars.y + 10);
    expect([drake.x, drake.y]).toEqual(DRAKE.at);
  });

  // Fleet 103 of testdata/4.4-early.sav, leaving system 1 for system 376.
  it("head along the hyperlane they leave by, in the axes the hyperlanes are drawn in", () => {
    const systems = byId(placedNode(1, 119.83, 38.74, [376]), placedNode(376, 130.92, 58.55, [1]));
    const leaving = fleetSummary({
      id: 103,
      at: [130.25577, 233.85087],
      heading: [136.9923, 244.70853],
    });
    const ctx = systemContext({
      ...NO_SOURCES,
      id: 1,
      ...placeIn(systems, 1),
      systems,
      details: systemDetails({ id: 1, fleets_present: [leaving] }),
    });
    const [{ heading }] = fleetsOf(ctx);
    const far = Math.hypot(heading!.x, heading!.y);
    const [exit] = ctx.exits;
    expect(heading!.x / far).toBeCloseTo(exit.dx, 3);
    expect(heading!.y / far).toBeCloseTo(exit.dy, 3);
  });
});

describe("fleets that share a point", () => {
  const camera = (scale: number) => {
    const cam = new Camera();
    cam.setViewport(800, 600);
    cam.scale = scale;
    return cam;
  };
  const crowd = [1, 2, 3, 4, 5, 6, 7].map((id) => ({ ...PATROL, id, at: [-60, 40] as Point }));
  type Point = [number, number];

  it("fan out by as much on screen at every zoom, and each is picked where it is drawn", () => {
    const ctx = withFleets([...crowd, { ...PATROL, id: 8, at: [-58, 40] }]);
    const fleets = fleetsOf(ctx);
    for (const scale of [1, 8]) {
      const cam = camera(scale);
      const spots = fleets.map((f) => {
        const { x, y } = drawnPoint(f, scale);
        return cam.worldToScreen(x, y, { x: 0, y: 0 });
      });
      for (let i = 0; i < 7; i++) {
        for (let j = 0; j < i; j++) {
          const apart = Math.hypot(spots[i].x - spots[j].x, spots[i].y - spots[j].y);
          expect(apart, `${i} and ${j} at ${scale}`).toBeGreaterThanOrEqual(20 - 1e-6);
        }
      }
      // One standing beside them keeps its own point.
      expect(drawnPoint(fleets[7], scale)).toEqual({ x: -58, y: 40 });
    }
    const cam = camera(8);
    for (const fleet of fleets.slice(0, 7)) {
      const at = drawnPoint(fleet, 8);
      expect(pickTarget(ctx, cam, at, () => null, null)).toEqual({ kind: "fleet", id: fleet.id });
    }
  });
});

describe("picking a fleet", () => {
  const cam = new Camera();
  cam.setViewport(800, 600);
  cam.scale = 2;
  const pick = (ctx: SystemContext, x: number, y: number) =>
    pickTarget(ctx, cam, { x, y }, () => null, null);

  it("takes its whole icon, a guardian's larger one included, and nothing past it", () => {
    const ctx = withFleets([PATROL, DRAKE]);
    expect(pick(ctx, -60, 40 + 5)).toEqual({ kind: "fleet", id: PATROL.id });
    expect(pick(ctx, 40, -90 + 7.5)).toEqual({ kind: "fleet", id: DRAKE.id });
    expect(pick(ctx, 40, -90 + 8.5)).toBeNull();
  });

  it("takes a fleet drawn over a body's disc, and the body where its middle is nearer", () => {
    const [x, y] = EARTH.layout!.at!;
    const ctx = withFleets([{ ...PATROL, at: [x + 4, y] }]);
    expect(pick(ctx, x + 4, y)).toEqual({ kind: "fleet", id: PATROL.id });
    expect(pick(ctx, x, y)).toEqual({ kind: "body", id: EARTH.id });
  });
});

describe("how a fleet is drawn", () => {
  const holderOf = (layer: StructuresLayer, id: number) =>
    layer.container.children.find((c) => c.label === `fleet:${id}`) as Container;

  /** The structures layer showing `ctx` at `scale`, its icons landed. */
  async function drawn(ctx: SystemContext, scale: number): Promise<StructuresLayer> {
    textureFetch.mode = "views";
    setTextureDecoder(() => Promise.resolve(new Texture()));
    const layer = new StructuresLayer();
    layer.rebuild(ctx);
    viewport(layer, scale);
    await until(() => expect(sprite(holderOf(layer, PATROL.id), "icon").visible).toBe(true));
    return layer;
  }

  it("with its owner's mark, and a line towards its heading that stops at it", async () => {
    const line = (layer: StructuresLayer) =>
      part(holderOf(layer, PATROL.id), "heading") as Graphics;
    const still = await drawn(withFleets([PATROL]), 2);
    expect(part(holderOf(still, PATROL.id), "swatch")).toBeDefined();
    expect(strokes(line(still))).toEqual([]);
    still.destroy();

    // 20 save units on: 40 pixels at this zoom, less than the line's longest.
    const near = await drawn(withFleets([{ ...PATROL, heading: [-80, 40] }]), 2);
    expect(strokes(line(near))).toHaveLength(1);
    const { minX, maxX } = line(near).getLocalBounds();
    expect(minX).toBeCloseTo(-20, 0);
    expect(maxX).toBeLessThan(0);
    near.destroy();

    const far = await drawn(withFleets([{ ...PATROL, heading: [-400, 40] }]), 2);
    expect(line(far).getLocalBounds().minX).toBeGreaterThan(-40);
    far.destroy();
  });

  it("follows a zoom to its place in the fan", async () => {
    const layer = await drawn(withFleets([PATROL, { ...PATROL, id: 30 }]), 2);
    const offset = () => (holderOf(layer, 30).x + 60) * SAVE_X_SIGN;
    const before = offset();
    viewport(layer, 4);
    expect(offset()).toBeCloseTo(before / 2);
    layer.destroy();
  });

  it("as a plain mark where no icon can be shown", async () => {
    textureFetch.mode = "views";
    textureFetch.fails = () => true;
    const layer = new StructuresLayer();
    layer.rebuild(withFleets([PATROL]));
    viewport(layer, 2);
    const mark = () => part(holderOf(layer, PATROL.id), "mark") as Graphics;
    await until(() => expect(mark().visible).toBe(true));
    expect(drawOps(mark()).length).toBeGreaterThan(0);
    layer.destroy();
  });

  it("with a name plate for a guardian alone", () => {
    const layer = new LabelsLayer();
    layer.rebuild(withFleets([PATROL, DRAKE]));
    viewport(layer, 2);
    const names = plateTexts(layer.container, "name");
    expect(names).toContain("Ether Drake");
    expect(names).not.toContain("Patrol");
    layer.destroy();
  });
});
