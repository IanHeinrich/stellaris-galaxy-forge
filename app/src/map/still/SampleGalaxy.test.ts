import { beforeEach, expect, it, vi } from "vitest";

vi.mock("../../api/gamedata", () => import("../../test/textures"));

import { Texture, type Container, type Graphics, type Renderer } from "pixi.js";
import type { OwnerEntry } from "../../lib/empires/ownership";
import { useGalaxyStore } from "../../store/galaxyStore";
import { openWith } from "../../test/session";
import { OPEN_RESULT } from "../../store/fixture";
import { armSession, resetStores } from "../../store/storeFixture";
import { lanesTo, name, placedNode } from "../../test/builders";
import { ACCENT_COLOR, ALLOWED_COLOR } from "../../lib/visual/style";
import { childByLabel, drawnText, drawOps, strokes, stubTextMeasurement } from "../layers/fixture";
import { SampleGalaxy, type GalaxySample } from "./SampleGalaxy";
import type { StillFrame } from "./stillRenderer";

stubTextMeasurement();
vi.stubGlobal("requestAnimationFrame", vi.fn());

const EMPIRE: OwnerEntry = {
  id: 1,
  label: "Made up",
  kind: "country",
  colors: { fill: 0x224488, outline: 0x88aaff },
};
/** Three systems that stand in no document, two of them an empire's. */
const MADE_UP: GalaxySample = {
  systems: [
    { ...placedNode(1, 0, 0), name: name("Home"), owner: 1, lanes: lanesTo(2) },
    { ...placedNode(2, 20, 0), name: name("Second"), owner: 1, lanes: lanesTo(1) },
    { ...placedNode(3, 60, 0), name: name("Free") },
  ],
  named: new Set([1]),
  planned: [{ a: { x: 20, y: 0 }, b: { x: 60, y: 0 } }],
  layers: ["owners", "lanes", "systems", "labels"],
  over: {
    owners: new Map([
      [1, 1],
      [2, 1],
    ]),
    table: new Map([[1, EMPIRE]]),
  },
  centre: { x: 20, y: 0 },
  scale: 3,
};

/** The names shown in `root`, whose children are the layers. */
const named = (root: Container) =>
  root.children.filter((layer) => layer.visible).flatMap((layer) => drawnText(layer));
/** The territories filled in the layers of `root` that show. */
const fills = (root: Container) =>
  root.children
    .filter((layer) => layer.visible)
    .flatMap((layer) => layer.getChildByLabel("territories")?.children ?? [])
    .flatMap((part) => (part.label === "fills" && part.visible ? part.children : []))
    .filter((fill) => fill.visible);

function mounted() {
  const render = vi.fn<(options: { container: Container }) => void>();
  const renderer = {
    resolution: 1,
    screen: { width: 1, height: 1 },
    resize: vi.fn(),
    render,
    canvas: {},
    generateTexture: () => Texture.EMPTY,
  } as unknown as Renderer;
  const drawn = vi.fn();
  const canvas = { width: 0, height: 0, getContext: () => ({ drawImage: drawn }) };
  const frame = { canvas, width: 150, height: 140 } as unknown as StillFrame;
  return { still: new SampleGalaxy(renderer), frame, render, drawn };
}

beforeEach(async () => {
  resetStores();
  armSession();
  await openWith(OPEN_RESULT);
});

it("draws a made-up galaxy alone, its territories and only the names asked for", () => {
  const { still, frame, render, drawn } = mounted();
  still.show(MADE_UP, frame);
  expect(drawn).toHaveBeenCalledOnce();
  const { container } = render.mock.calls[0][0];
  expect(named(container)).toContain("Home");
  expect(named(container)).not.toContain("Second");
  expect(fills(container)).toHaveLength(1);
});

it("draws only the layers asked for, and the next sample in place of the last", () => {
  const { still, frame, render } = mounted();
  still.show(MADE_UP, frame);
  still.show({ ...MADE_UP, layers: ["systems"], planned: [], named: new Set() }, frame);
  const { container } = render.mock.lastCall![0];
  expect(render.mock.calls[0][0].container).toBe(container);
  expect(named(container)).toEqual([]);
  expect(fills(container)).toEqual([]);
});

it("rings each point marked, in place of the last sample's", () => {
  const { still, frame, render } = mounted();
  const rings = () => {
    const marks = childByLabel(render.mock.lastCall![0].container, "newSystems") as Graphics;
    return strokes(marks).map(({ color }) => color);
  };
  still.show({ ...MADE_UP, marked: [{ x: 0, y: 0 }] }, frame);
  expect(rings()).toEqual([ALLOWED_COLOR]);
  still.show(MADE_UP, frame);
  expect(rings()).toEqual([]);
});

it("spots each point over the stars, in place of the last sample's", () => {
  const { still, frame, render } = mounted();
  const spots = () => childByLabel(render.mock.lastCall![0].container, "spots") as Graphics;
  const spotted = [
    { x: 0, y: 0 },
    { x: 60, y: 0 },
  ];
  still.show({ ...MADE_UP, spots: spotted, scale: 4 }, frame);
  const { container } = render.mock.lastCall![0];
  expect(drawOps(spots())).toMatchObject([
    { action: "fill", color: ACCENT_COLOR, segments: [[0, 0, 1, 60, 0, 1]] },
  ]);
  expect(container.children.at(-1)).toBe(spots());
  still.show(MADE_UP, frame);
  expect(drawOps(spots())).toEqual([]);
});

it("draws an empire whose id is that of one the map has hidden", () => {
  useGalaxyStore.setState({ hiddenCountries: new Set([1]) });
  const { still, frame, render } = mounted();
  still.show(MADE_UP, frame);
  expect(fills(render.mock.lastCall![0].container)).toHaveLength(1);
});
