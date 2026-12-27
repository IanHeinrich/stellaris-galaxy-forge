import type { Renderer } from "pixi.js";
import { beforeEach, expect, it, vi } from "vitest";

vi.mock("../../../api/gamedata", () => import("../../../test/textures"));
vi.mock("../layers/textures", async (actual) => ({
  ...(await actual<object>()),
  bakeSceneTextures: () => blankSceneTextures(),
}));

import type { PlacedSystem } from "../../../generated/PlacedSystem";
import type { PlanetSummary } from "../../../generated/PlanetSummary";
import { bodyScalesOf, useGameDataStore } from "../../../store/gameDataStore";
import { resetStores } from "../../../store/storeFixture";
import { placedNode, saveBody, systemDetails } from "../../../test/builders";
import { sources } from "../contextFixture";
import { blankSceneTextures, stubTextMeasurement } from "../drawFixture";
import { hazy } from "../layers/bodiesFixture";
import { drawnDisc, drawnHaze } from "../geometry";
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

it("shows one star large, with its light inside the picture's edge", () => {
  const { planetClasses, summary } = useGameDataStore.getState();
  const lone = (planetClass: string, starClass: string) => {
    const star = { planetClass, starClass, view: planetClasses.get(planetClass) };
    const picture = framed(pictured(starAlone(star, bodyScalesOf({ summary }))), 300, 300);
    const [{ placement, look }] = picture.ctx.bodies;
    expect(picture.ctx.bodies).toHaveLength(1);
    return drawnDisc(placement.disc, picture.scale, look) * picture.scale;
  };
  expect(lone("pc_g_star", "sc_g")).toBeCloseTo(144 / 1.7);
  expect(lone("pc_pulsar", "sc_pulsar")).toBeCloseTo(144 / 3);
});

it("keeps its layers between pictures, and draws each once", () => {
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
  const picture = new SystemPicture(renderer);
  picture.show(system(SUN, FAR), { canvas, width: 300, height: 200 });
  picture.show(system(SUN, FAR), { canvas, width: 300, height: 200 });
  expect(render).toHaveBeenCalledTimes(2);
  expect(copied).toHaveBeenCalledTimes(2);
  const [first, second] = render.mock.calls.map(([{ container }]) => container);
  expect(second).toBe(first);
  expect([canvas.width, canvas.height]).toEqual([300, 200]);
});
