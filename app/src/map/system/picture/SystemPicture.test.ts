import { Sprite, type Container, type Graphics, type Renderer } from "pixi.js";
import { beforeEach, expect, it, vi } from "vitest";

vi.mock("../../../api/gamedata", () => import("../../../test/textures"));
vi.mock("../layers/textures", async (actual) => ({
  ...(await actual<object>()),
  bakeSceneTextures: () => blankSceneTextures(),
}));

import type { PlacedSystem } from "../../../generated/PlacedSystem";
import type { PlanetSummary } from "../../../generated/PlanetSummary";
import { VANILLA_BODY_SCALES } from "../../../lib/details/discs";
import { useGameDataStore } from "../../../store/gameDataStore";
import { resetStores } from "../../../store/storeFixture";
import { placedNode, saveBody, systemDetails } from "../../../test/builders";
import { sources } from "../contextFixture";
import { blankSceneTextures, stubTextMeasurement, viewport } from "../drawFixture";
import { BodiesLayer } from "../layers/BodiesLayer";
import { hazy } from "../layers/bodiesFixture";
import { drawnDisc, drawnHaze, SELECTED_GAP_PX } from "../geometry";
import { framed } from "./framing";
import { starAlone } from "./starAlone";
import { pictured, SystemPicture } from "./SystemPicture";

stubTextMeasurement();
vi.stubGlobal("requestAnimationFrame", vi.fn());

const SUN = saveBody(1, "pc_g_star", [0, 0], 0, 20);
const FAR = saveBody(2, "pc_barren", [200, 0], 200, 12, SUN);
const system = (...planets: PlanetSummary[]): PlacedSystem => ({
  node: { ...placedNode(6, -50, -20), star_class: "sc_g" },
  details: systemDetails({ id: 6, planets }),
  roll: null,
});

beforeEach(() => {
  resetStores();
  useGameDataStore.setState({
    status: "ready",
    starClasses: new Map(sources.starClasses),
    planetClasses: new Map(sources.planetClasses),
  });
});

it("shows a system's bodies with no exits, radius tags or locks, whatever the map shows", () => {
  const ctx = pictured(system(SUN, FAR));
  expect(ctx.bodies.map((b) => b.placement.id)).toEqual([1, 2]);
  expect(ctx.neighbours).toEqual([]);
  expect(ctx.lockedBodies.size).toBe(0);
  expect(ctx.sceneLayers).toMatchObject({ labels: false, orbitRadii: false, details: false });
});

/** The picture of a system of `planets`, 300 by 300: its bodies' points from the middle and drawn radii, in pixels. */
const drawnIn = (...planets: PlanetSummary[]) => {
  const { ctx, centre, scale } = framed(pictured(system(...planets)), 300, 300);
  return ctx.bodies.map(({ placement: { x, y, disc }, look, atmosphere }) => ({
    x: (x - centre.x) * scale,
    y: (y - centre.y) * scale,
    own: disc * scale,
    r: drawnDisc(disc, scale, look) * scale,
    haze: drawnHaze({ atmosphere, look }, drawnDisc(disc, scale, look), scale) * scale,
  }));
};
const gap = (a: { x: number; y: number; r: number }, b: { x: number; y: number; r: number }) =>
  Math.hypot(a.x - b.x, a.y - b.y) - a.r - b.r;

it("shows bodies in proportion to each other, with the farthest at the picture's edge", () => {
  const [sun, far] = drawnIn(SUN, saveBody(2, "pc_barren", [200, 0], 200, 30, SUN));
  expect(sun.r).toBeCloseTo(sun.own);
  expect(far.r).toBeCloseTo(far.own);
  expect(Math.abs(far.x) + far.r).toBeCloseTo(144);
});

it("draws a small body and its haze at the system view's least size only where that leaves a gap", () => {
  useGameDataStore.setState({ planetClasses: new Map([["pc_barren", hazy("pc_barren")]]) });
  const LONE = saveBody(3, "pc_barren", [300, 0], 300, 1, SUN);
  const PLANET = saveBody(4, "pc_barren", [0, 300], 300, 12, SUN);
  const MOON = { ...saveBody(5, "pc_barren", [0, 308], 8, 1, PLANET), moon: true };
  const [, lone, planet, moon] = drawnIn(SUN, LONE, PLANET, MOON);
  expect(lone.r).toBeCloseTo(2.1);
  expect(moon.r).toBeLessThan(2.1);
  expect(moon.r).toBeGreaterThanOrEqual(moon.own);
  expect(planet.r).toBeCloseTo(planet.own);
  expect(lone.haze).toBeCloseTo(2);
  expect(gap(planet, moon) - planet.haze - moon.haze).toBeGreaterThanOrEqual(1.5);
});

/** Each star's own light as the picture of `system` draws it: its middle and how far it reaches, in pixels. */
const lightIn = (placed: PlacedSystem, width = 300, height = 300) => {
  const { ctx, centre, scale } = framed(pictured(placed), width, height);
  const layer = new BodiesLayer(blankSceneTextures());
  layer.rebuild(ctx);
  viewport(layer, scale);
  const ends = layer.container.children.map((holder) =>
    Math.max(
      ...holder.children
        .filter((part) => part instanceof Sprite)
        .map((part) => Math.hypot(part.x, part.y) + Math.max(part.width, part.height) / 2),
    ),
  );
  layer.destroy();
  return ctx.bodies.map(({ placement: { x, y } }, i) => ({
    x: (x - centre.x) * scale,
    y: (y - centre.y) * scale,
    reach: ends[i] * scale,
  }));
};
const lone = (planetClass: string, starClass: string) =>
  starAlone({ planetClass, starClass, view: undefined }, VANILLA_BODY_SCALES);

it.each([
  ["pc_g_star", "sc_g"],
  ["pc_black_hole", "sc_black_hole"],
  ["pc_pulsar", "sc_pulsar"],
  ["pc_neutron_star", "sc_neutron_star"],
])("shows %s alone with all of its light, out to the picture's edge", (planetClass, starClass) => {
  const [light] = lightIn(lone(planetClass, starClass));
  expect(light).toMatchObject({ x: 0, y: 0 });
  expect(light.reach).toBeCloseTo(144);
});

it("fits two stars far apart to the picture, the system's centre or not, with all of their light", () => {
  const pulsar = {
    ...saveBody(2, "pc_pulsar", [200, -60], 209, 20, SUN),
    star_class: "sc_pulsar",
    own_line: false,
  };
  const lights = lightIn(system(SUN, pulsar), 400, 300);
  const edge = (side: (light: (typeof lights)[number]) => number) => Math.max(...lights.map(side));
  const [left, right] = [edge((l) => l.reach - l.x), edge((l) => l.reach + l.x)];
  const [top, bottom] = [edge((l) => l.reach - l.y), edge((l) => l.reach + l.y)];
  expect(left).toBeCloseTo(right);
  expect(top).toBeCloseTo(bottom);
  expect(Math.max(left / 194, top / 144)).toBeCloseTo(1);
});

/** The picture of the place of `body`, among `planets`, as the window that adds one draws it. */
const placeOf = (body: number, ...planets: PlanetSummary[]) =>
  framed(pictured({ system: system(...planets), body }), 150, 132);

const MOON = { ...saveBody(3, "pc_barren", [200, 8], 8, 4, FAR), moon: true };
const NEW = saveBody(9, "pc_barren", [0, 100], 100, 12, SUN);

it("shows where a new planet goes among the system's others, without their moons, its orbit marked", () => {
  const { ctx } = placeOf(9, SUN, FAR, MOON, NEW);
  expect(ctx.bodies.map((b) => b.placement.id)).toEqual([1, 2, 9]);
  expect(ctx.drag).toMatchObject({ body: 9, tone: "own" });
  expect(ctx.bodyById.get(9)?.placement.ring).toEqual({ cx: 0, cy: 0, radius: 100 });
});

it("shows where a new moon goes about its planet, in the middle and large enough to tell them apart", () => {
  const added = { ...saveBody(9, "pc_barren", [200, -14], 14, 6, FAR), moon: true };
  const { ctx, scale } = placeOf(9, SUN, FAR, MOON, added);
  expect(ctx.bodies.map((b) => b.placement.id)).toEqual([2, 3, 9]);
  const [planet, , moon] = ctx.bodies.map(({ placement: { x, y, disc }, look }) => ({
    x: x * scale,
    y: y * scale,
    r: drawnDisc(disc, scale, look) * scale,
  }));
  expect([planet.x, planet.y]).toEqual([0, 0]);
  expect(ctx.bodyById.get(9)?.placement.ring).toEqual({ cx: 0, cy: 0, radius: 14 });
  expect(gap(planet, moon)).toBeGreaterThanOrEqual(2);
  expect(Math.hypot(moon.x, moon.y) + moon.r).toBeGreaterThan(50);
  expect(ctx.belts).toEqual([]);
});

it.each([
  ["below", [200, -14]],
  ["beside", [214, 0]],
] as const)("keeps the whole ring round a new moon %s its planet in the picture", (_, at) => {
  const added = { ...saveBody(9, "pc_barren", [...at], 14, 6, FAR), moon: true };
  const { ctx, centre, scale } = placeOf(9, SUN, FAR, MOON, added);
  const { x, y, disc } = ctx.bodyById.get(9)!.placement;
  const ring = drawnDisc(disc, scale, ctx.bodyById.get(9)!.look) * scale + SELECTED_GAP_PX + 1;
  const [px, py] = [(x - centre.x) * scale + 75, (y - centre.y) * scale + 66];
  expect(Math.min(px - ring, py - ring)).toBeGreaterThanOrEqual(0);
  expect(px + ring).toBeLessThanOrEqual(150);
  expect(py + ring).toBeLessThanOrEqual(132);
});

it("draws a small new body larger than the others' least size, as long as it touches nothing", () => {
  const small = (id: number, x: number, y: number) =>
    saveBody(id, "pc_barren", [x, y], Math.hypot(x, y), 1, SUN);
  const radii = (...planets: PlanetSummary[]) => {
    const { ctx, scale } = placeOf(9, SUN, small(2, 300, 0), ...planets);
    return new Map(
      ctx.bodies.map(({ placement: { id, disc }, look }) => [
        id,
        drawnDisc(disc, scale, look) * scale,
      ]),
    );
  };
  const alone = radii(small(9, 0, 150));
  expect(alone.get(2)).toBeCloseTo(2.1);
  expect(alone.get(9)).toBeCloseTo(4.2);

  const beside = radii(small(3, 18, 150), small(9, 0, 150));
  const { scale } = placeOf(9, SUN, small(2, 300, 0), small(3, 18, 150), small(9, 0, 150));
  expect(beside.get(9)).toBeLessThan(4.2);
  expect(18 * scale - beside.get(3)! - beside.get(9)!).toBeGreaterThanOrEqual(1.99);
});

/** A picture whose renderer draws nothing, and where it is copied to. */
function made() {
  const render = vi.fn();
  const renderer = {
    resolution: 1,
    screen: { width: 300, height: 300 },
    resize: vi.fn(),
    render,
    canvas: {},
  } as unknown as Renderer;
  const copied = vi.fn();
  const canvas = {
    width: 0,
    height: 0,
    getContext: () => ({ drawImage: copied }),
  } as unknown as HTMLCanvasElement;
  return { picture: new SystemPicture(renderer), render, copied, canvas };
}

it("draws a system whose star and planet are of classes the install lacks", () => {
  const sun = saveBody(1, "pc_mod_star", [0, 0], 0, 20);
  const shown = system(sun, saveBody(2, "pc_mod_world", [200, 0], 200, 12, sun));
  const { picture, copied, canvas } = made();
  picture.show(
    { ...shown, node: { ...shown.node, star_class: "sc_mod" } },
    { canvas, width: 300, height: 200 },
  );
  expect(copied).toHaveBeenCalledTimes(1);
  expect(drawnIn(sun, saveBody(2, "pc_mod_world", [200, 0], 200, 12, sun))).toHaveLength(2);
});

it("draws a new body over its dashed orbit, and the orbit over the rest", () => {
  const { render, canvas, picture } = made();
  picture.show({ system: system(SUN, FAR, NEW), body: 9 }, { canvas, width: 150, height: 132 });
  const { children } = render.mock.calls[0][0].container as Container;
  const at = (label: string) => children.findIndex((child) => child.label === label);
  expect(at("drag")).toBeGreaterThan(at("orbits"));
  expect(at("bodies")).toBe(at("drag") + 1);
  expect((children[at("drag")] as Graphics).context.instructions).not.toEqual([]);
});

it("keeps its layers between pictures, and draws each once", () => {
  const { picture, render, copied, canvas } = made();
  picture.show(system(SUN, FAR), { canvas, width: 300, height: 200 });
  picture.show(system(SUN, FAR), { canvas, width: 300, height: 200 });
  expect(render).toHaveBeenCalledTimes(2);
  expect(copied).toHaveBeenCalledTimes(2);
  const [first, second] = render.mock.calls.map(([{ container }]) => container);
  expect(second).toBe(first);
  expect([canvas.width, canvas.height]).toEqual([300, 200]);
});
