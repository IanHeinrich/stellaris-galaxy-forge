import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../api/gamedata", () => import("../../test/textures"));

import { type BitmapText, type Container, type Graphics, Texture } from "pixi.js";
import type { FleetSummary } from "../../generated/FleetSummary";
import { SAVE_GEOMETRY } from "../../lib/details/saveGeometry";
import { SAVE_X_SIGN, SAVE_Y_SIGN } from "../../lib/geometry/geometry";
import { ownerColor } from "../../lib/visual/ownerColors";
import { setTextureDecoder } from "../../lib/visual/textures";
import {
  byId,
  countryNode,
  fleetSummary,
  megastructureSummary,
  placedNode,
  shipSizeView,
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
import { groupFleets, zoomStep } from "./fleetGroups";
import { drawnDisc, drawnPoint } from "./geometry";
import { part, resetTextures, sprite } from "./layers/bodiesFixture";
import { LabelsLayer } from "./layers/LabelsLayer";
import { StructuresLayer } from "./layers/StructuresLayer";
import { pickTarget } from "./picking";
import { NO_SOURCES, placeIn, type SystemSources } from "./sources";
import { GUARDIAN_ICON_PX } from "./structures/fleet";
import { STRUCTURE_ICON_PX } from "./structures/structure";

stubTextMeasurement();
beforeEach(resetTextures);
afterEach(resetTextures);

const OWNER = countryNode({ id: 3 });
const SHIP_SIZES = new Map(
  [
    shipSizeView("corvette", { icon: "ship_size_military_1", role: "military" }),
    shipSizeView("ether_drake", { icon: "ship_size_space_monster" }),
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

const fleetsOf = (ctx: SystemContext) =>
  ctx.structures.filter((s) => s.kind === "fleet" || s.kind === "fleet_group");

/** `ctx` with its fleets grouped as the scene draws them at `scale`. */
const grouped = (ctx: SystemContext, scale: number): SystemContext => ({
  ...ctx,
  structures: groupFleets(ctx, scale),
});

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

describe("fleets that overlap on screen", () => {
  const camera = (scale: number) => {
    const cam = new Camera();
    cam.setViewport(800, 600);
    cam.scale = scale;
    return cam;
  };
  /** `count` fleets of `owner` from `id` on, parked `apart` save units from each other. */
  const parked = (id: number, count: number, owner: number, apart = 1.4) =>
    Array.from({ length: count }, (_, i): FleetSummary => {
      const at: [number, number] = [-60 + apart * i, 40];
      return { ...PATROL, id: id + i, owner, at, military: true, military_power: i };
    });
  const kinds = (ctx: SystemContext) => fleetsOf(ctx).map((s) => [s.kind, s.id, s.members]);

  it("fan out up to four, apart at every zoom, each picked where it is drawn", () => {
    const ctx = withFleets(parked(1, 4, OWNER.id));
    for (const scale of [1.6, 5]) {
      const cam = camera(scale);
      const shown = grouped(ctx, scale);
      const fleets = fleetsOf(shown);
      expect(kinds(shown)).toEqual([1, 2, 3, 4].map((id) => ["fleet", id, null]));
      const across = fleets.map((f) => {
        const { x, y } = drawnPoint(f, scale);
        return cam.worldToScreen(x, y, { x: 0, y: 0 }).x;
      });
      for (let i = 1; i < 4; i++) expect(across[i] - across[i - 1]).toBeCloseTo(20);
      for (const fleet of fleets) {
        const at = drawnPoint(fleet, scale);
        expect(pickTarget(shown, cam, at, () => null, null)).toEqual({
          kind: "fleet",
          id: fleet.id,
        });
      }
    }
  });

  it("stand as one count for each owner past four, a guardian and a lone fleet as themselves", () => {
    const boss = { ...DRAKE, id: 90, at: [-60, 40] as [number, number] };
    const ctx = withFleets([...parked(1, 6, 3), ...parked(10, 5, 4), ...parked(30, 1, 7), boss]);
    const shown = grouped(ctx, 1.6);
    expect(kinds(shown)).toEqual([
      ["fleet", 90, null],
      ["fleet_group", 1, [1, 2, 3, 4, 5, 6]],
      ["fleet_group", 10, [10, 11, 12, 13, 14]],
      ["fleet", 30, null],
    ]);
    // The number beside a count is picked as its icon is.
    const cam = camera(1.6);
    const count = fleetsOf(shown)[1];
    const { x, y } = drawnPoint(count, 1.6);
    const number = { x: x + (SAVE_X_SIGN * (count.iconPx / 2 + 4)) / 1.6, y };
    expect(pickTarget(shown, cam, number, () => null, null)).toEqual({
      kind: "fleet_group",
      id: 1,
    });
  });

  it("stand one by one while their count is spread out, and another owner's stay a count", () => {
    const fleets = [...parked(1, 6, 3), ...parked(10, 5, 4)];
    const ctx = withFleets(fleets, { spreadFleets: [1, 2, 3, 4, 5, 6] });
    const shown = grouped(ctx, 1.6);
    expect(kinds(shown)).toEqual([
      ...[1, 2, 3, 4, 5, 6].map((id) => ["fleet", id, null]),
      ["fleet_group", 10, [10, 11, 12, 13, 14]],
    ]);
    for (const fleet of fleetsOf(shown).slice(0, 6)) {
      expect(pickTarget(shown, camera(1.6), drawnPoint(fleet, 1.6), () => null, null)).toEqual({
        kind: "fleet",
        id: fleet.id,
      });
    }
  });

  it("come apart as the view zooms in", () => {
    const ctx = withFleets(parked(1, 6, 3, 4));
    expect(kinds(grouped(ctx, 1.6))).toEqual([["fleet_group", 1, [1, 2, 3, 4, 5, 6]]]);
    const close = grouped(ctx, 8);
    expect(kinds(close)).toEqual([1, 2, 3, 4, 5, 6].map((id) => ["fleet", id, null]));
    expect(drawnPoint(fleetsOf(close)[5], 8)).toEqual({ x: -40, y: 40 });
  });

  it("are the same objects through a zoom that groups them no differently", () => {
    const ctx = withFleets([...parked(1, 6, 3), DRAKE]);
    const step = zoomStep(1.6);
    const first = groupFleets(ctx, step * 1.01);
    expect(groupFleets(ctx, step * 1.15, first)).toBe(first);
    expect(groupFleets(ctx, step * 16, first)).not.toBe(first);
  });

  it("stand to the side of the star and the starbase, alone or in a group", () => {
    const starbase = starbaseSummary({ level: STARPORT.key, at: [28.2, -28.2] });
    const crowd = parked(1, 7, 3).map((f, i): FleetSummary => ({ ...f, at: [i, 2] }));
    const lone = { ...PATROL, id: 50, at: [29.2, -29.2] as [number, number] };
    const ctx = withStructures(withFleets([...crowd, lone]), [], {
      levels: [STARPORT],
      stations: [starbase],
    });
    for (const scale of [1.6, 4, 12]) {
      const shown = grouped(ctx, scale);
      const sun = shown.bodyById.get(SUN.id)!;
      const reach = drawnDisc(sun.placement.disc, scale, sun.look);
      for (const fleet of fleetsOf(shown)) {
        const { x, y } = drawnPoint(fleet, scale);
        const half = fleet.iconPx / 2 / scale;
        const from = (px: number, py: number) => Math.hypot(x - px, y - py);
        expect(from(0, 0), `${fleet.id} at ${scale}`).toBeGreaterThan(reach + half * 0.8);
        expect(from(28.2, -28.2), `${fleet.id} at ${scale}`).toBeGreaterThan(half * 1.8);
      }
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

  // Fleets 1 and 2 of testdata/4.6-day-one.sav, 1.41 units from the starbase of system 459.
  it("gives way to a starbase whose middle is nearer", () => {
    const starbase = starbaseSummary({ level: STARPORT.key, at: [28.2, -28.2] });
    const ctx = withStructures(
      withFleets([
        { ...PATROL, id: 1, at: [27.2, -29.2] },
        { ...PATROL, id: 2, at: [27.2, -27.2] },
      ]),
      [],
      { levels: [STARPORT], stations: [starbase] },
    );
    expect(pick(ctx, 28.2, -28.2)).toEqual({ kind: "starbase", id: starbase.id });
    expect(pick(ctx, 27.2, -29.2)).toEqual({ kind: "fleet", id: 1 });
    expect(pick(ctx, 27.2, -27.2)).toEqual({ kind: "fleet", id: 2 });
  });

  describe("shown as a count", () => {
    const at = EARTH.layout!.at!;
    const crowd = [20, 21, 22, 23, 24].map((id) => ({ ...PATROL, id, at }));
    /** What is `right` and `down` screen pixels from the middle of the count's icon in `ctx`. */
    const pickFrom = (ctx: SystemContext, scale: number, right: number, down: number) => {
      const zoomed = new Camera();
      zoomed.setViewport(800, 600);
      zoomed.scale = scale;
      const count = fleetsOf(ctx)[0];
      expect(count).toMatchObject({ kind: "fleet_group", id: 20 });
      const { x, y } = drawnPoint(count, scale);
      const point = { x: x + (SAVE_X_SIGN * right) / scale, y: y + (SAVE_Y_SIGN * down) / scale };
      return pickTarget(ctx, zoomed, point, () => null, null);
    };
    const half = STRUCTURE_ICON_PX / 2;
    /** Across the icon, its right part too, and on the number at its upper right. */
    const DRAWN = [
      [0, 0],
      [half - 1, 0],
      [half + 2, -4],
      [half + 6, -4],
    ];

    it("takes its icon and its number over the planet it stands at, however large", () => {
      const ctx = withFleets(crowd);
      for (const scale of [2, 40]) {
        const shown = grouped(ctx, scale);
        for (const [right, down] of DRAWN) {
          expect(pickFrom(shown, scale, right, down), `${right},${down} at ${scale}`).toEqual({
            kind: "fleet_group",
            id: 20,
          });
        }
      }
      // Past the number, below it and beside the icon, the planet's disc shows.
      for (const [right, down] of [
        [half + 12, -4],
        [half + 4, half - 2],
        [-half - 2, 0],
      ]) {
        expect(pickFrom(grouped(ctx, 40), 40, right, down), `${right},${down}`).toEqual({
          kind: "body",
          id: EARTH.id,
        });
      }
    });

    it("takes them over a megastructure beneath", () => {
      const row = megastructureSummary({ id: 9, kind: "dyson_sphere_5", at: PATROL.at });
      const away = crowd.map((fleet) => ({ ...fleet, at: PATROL.at }));
      const ctx = grouped(withStructures(withFleets(away), [row]), 2);
      expect(ctx.structures.some((s) => s.kind === "megastructure")).toBe(true);
      for (const [right, down] of DRAWN) {
        expect(pickFrom(ctx, 2, right, down), `${right},${down}`).toEqual({
          kind: "fleet_group",
          id: 20,
        });
      }
    });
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
    // From the edge of the icon's art, 0.4 of its width out, less half the line's own width.
    expect(maxX * 2).toBeCloseTo(-0.4 * STRUCTURE_ICON_PX + 0.75);
    near.destroy();

    const far = await drawn(withFleets([{ ...PATROL, heading: [-400, 40] }]), 2);
    expect(line(far).getLocalBounds().minX).toBeGreaterThan(-40);
    far.destroy();
  });

  it("with its owner's mark off the line where that leaves by the same corner", async () => {
    const corner = async (heading: [number, number] | undefined) => {
      const layer = await drawn(withFleets([{ ...PATROL, heading }]), 2);
      const mark = part(holderOf(layer, PATROL.id), "swatch") as Graphics;
      const { minX, maxX } = mark.getLocalBounds();
      layer.destroy();
      return Math.sign(((minX + maxX) / 2) * SAVE_X_SIGN);
    };
    expect(await corner(undefined)).toBe(1);
    expect(await corner([-60 + SAVE_X_SIGN * 50, 90])).toBe(-1);
    expect(await corner([-60 - SAVE_X_SIGN * 50, 90])).toBe(1);
  });

  it("with the number of a group of one owner's beside one icon", () => {
    const layer = new StructuresLayer();
    const crowd = [20, 21, 22, 23, 24].map((id) => ({ ...PATROL, id }));
    layer.rebuild(grouped(withFleets(crowd), 2));
    viewport(layer, 2);
    expect(layer.container.children).toHaveLength(1);
    const holder = layer.container.children[0] as Container;
    expect((part(holder, "count") as BitmapText).text).toBe("5");
    layer.destroy();
  });

  it("follows a zoom to its place in the fan", async () => {
    const layer = await drawn(grouped(withFleets([PATROL, { ...PATROL, id: 30 }]), 2), 2);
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
