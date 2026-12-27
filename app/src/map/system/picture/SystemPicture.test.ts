import type { Container, Graphics, Renderer } from "pixi.js";
import { beforeEach, expect, it, vi } from "vitest";

vi.mock("../../../api/gamedata", () => import("../../../test/textures"));
vi.mock("../layers/textures", async (actual) => ({
  ...(await actual<object>()),
  bakeSceneTextures: () => blankSceneTextures(),
}));

import type { PlacedSystem } from "../../../generated/PlacedSystem";
import type { PlanetSummary } from "../../../generated/PlanetSummary";
import { useGameDataStore } from "../../../store/gameDataStore";
import { resetStores } from "../../../store/storeFixture";
import { placedNode, saveBody, systemDetails } from "../../../test/builders";
import { sources } from "../contextFixture";
import { blankSceneTextures, stubTextMeasurement } from "../drawFixture";
import { hazy } from "../layers/bodiesFixture";
import { drawnDisc, drawnHaze } from "../geometry";
import { framed } from "./framing";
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

/** The picture of a system of `planets`, 300 by 300: its bodies' points and drawn radii, in pixels. */
const drawnIn = (...planets: PlanetSummary[]) => {
  const { ctx, scale } = framed(pictured(system(...planets)), 300, 300);
  return ctx.bodies.map(({ placement: { x, y, disc }, look, atmosphere }) => ({
    x: x * scale,
    y: y * scale,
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

/** A picture's own objects: what it draws with, and the canvas it draws into. */
const drawing = () => {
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
  return { render, copied, canvas, picture: new SystemPicture(renderer) };
};

it("draws a new body over its dashed orbit, and the orbit over the rest", () => {
  const { render, canvas, picture } = drawing();
  picture.show({ system: system(SUN, FAR, NEW), body: 9 }, { canvas, width: 150, height: 132 });
  const { children } = render.mock.calls[0][0].container as Container;
  const at = (label: string) => children.findIndex((child) => child.label === label);
  expect(at("drag")).toBeGreaterThan(at("orbits"));
  expect(at("bodies")).toBe(at("drag") + 1);
  expect((children[at("drag")] as Graphics).context.instructions).not.toEqual([]);
});

it("keeps its layers between pictures, and draws each once", () => {
  const { render, copied, canvas, picture } = drawing();
  picture.show(system(SUN, FAR), { canvas, width: 300, height: 200 });
  picture.show(system(SUN, FAR), { canvas, width: 300, height: 200 });
  expect(render).toHaveBeenCalledTimes(2);
  expect(copied).toHaveBeenCalledTimes(2);
  const [first, second] = render.mock.calls.map(([{ container }]) => container);
  expect(second).toBe(first);
  expect([canvas.width, canvas.height]).toEqual([300, 200]);
});
