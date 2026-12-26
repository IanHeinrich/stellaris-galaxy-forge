import type { Renderer } from "pixi.js";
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
import { drawnDisc } from "../geometry";
import { enlarged } from "./enlarge";
import { pictured, SystemPicture } from "./SystemPicture";

stubTextMeasurement();
vi.stubGlobal("requestAnimationFrame", vi.fn());

const SUN = saveBody(1, "pc_g_star", [0, 0], 0, 20);
const FAR = saveBody(2, "pc_barren", [200, 0], 200, 12, SUN);
const NEXT = saveBody(3, "pc_barren", [208, 0], 208, 12, SUN);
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

it("draws bodies twice as large, less where that would lay one over another", () => {
  // Near enough that no body is held at its least or its most pixels.
  const scale = 4;
  const discs = (...planets: PlanetSummary[]) => {
    const ctx = pictured(system(...planets));
    const reach = (of: typeof ctx) =>
      of.bodies.map((b) => drawnDisc(b.placement.disc, scale, { ...b.look, flat: false }));
    return { own: reach(ctx), larger: reach(enlarged(ctx, scale)) };
  };
  const alone = discs(SUN, FAR);
  expect(alone.larger[0]).toBeCloseTo(alone.own[0] * 2);
  expect(alone.larger[1]).toBeCloseTo(alone.own[1] * 2);

  const { own, larger } = discs(SUN, FAR, NEXT);
  expect(larger[0]).toBeCloseTo(own[0] * 2);
  expect(larger[1]).toBeGreaterThan(own[1]);
  expect(larger[1] + larger[2]).toBeCloseTo(8);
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
