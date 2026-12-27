import { afterEach, beforeEach, expect, it, vi } from "vitest";

vi.mock("../../api/gamedata", () => import("../../test/textures"));

import {
  Graphics,
  Mesh,
  Sprite,
  Texture,
  type Container,
  type FillStyle,
  type GraphicsInstructions,
  type GraphicsPath,
  type Renderer,
} from "pixi.js";
import { empireLook } from "../../lib/empires/empireLook";
import { ownerColors } from "../../lib/visual/ownerColors";
import { clearTextures, setTextureDecoder } from "../../lib/visual/textures";
import { OPEN_RESULT } from "../../store/fixture";
import { armSession, resetStores } from "../../store/storeFixture";
import { countryNode } from "../../test/builders";
import { openWith } from "../../test/session";
import { getTextures, resetTextureFetch, textureFetch } from "../../test/textures";
import { until } from "../../test/wait";
import { childByLabel, drawnLabels, drawnText, stubTextMeasurement } from "../layers/fixture";
import * as regionPainter from "../layers/regionPainter";
import { TerritoryLook } from "../layers/territoryLook";
import { BORDER_STILLS, borderSample, type BorderView, type SampleEmpire } from "./borderSample";
import { SampleGalaxy } from "./SampleGalaxy";
import type { StillFrame } from "./stillRenderer";

stubTextMeasurement();
vi.stubGlobal("requestAnimationFrame", vi.fn());

const COUNTRY = countryNode({
  colors: ["red", "blue"],
  painted_border: "red",
  painted_fill: "blue",
  flag_icon: { category: "pointy", file: "flag_pointy_2.dds" },
});
const PALETTE = new Map(
  [
    ["red", "#c02020"],
    ["blue", "#2040c0"],
  ].map(([name, map]) => [name, { name, map, flag: map, ship: map }]),
);
const EMPIRE: SampleEmpire = {
  label: empireLook(COUNTRY).name,
  country: COUNTRY,
  colors: ownerColors(COUNTRY, 0, PALETTE),
};

/** What the map's own layers draw of `empire` seen from `view`, in a frame `width` across. */
function drawnFrom(view: BorderView, empire = EMPIRE, width = 190): Container {
  const render = vi.fn<(options: { container: Container }) => void>();
  const renderer = {
    resolution: 1,
    screen: { width: 1, height: 1 },
    resize: vi.fn(),
    render,
    canvas: {},
    generateTexture: () => Texture.EMPTY,
  } as unknown as Renderer;
  const canvas = { width: 0, height: 0, getContext: () => ({ drawImage: vi.fn() }) };
  const frame = { canvas, width, height: width * 0.75 } as unknown as StillFrame;
  new SampleGalaxy(renderer).show(borderSample(empire, view), frame);
  return render.mock.lastCall![0].container;
}

/** What one fill or stroke is painted with, and along what. */
function drawing({ data }: GraphicsInstructions): unknown {
  const { style, path } = data as { style?: FillStyle; path?: GraphicsPath };
  return [style?.color, style?.alpha, path?.instructions.map((step) => step.data)];
}

/** Every colour, strength and line the territories in `root` are painted with. */
function paint(root: Container): string {
  const read = (node: Container): unknown[] => [
    node.alpha,
    node.tint,
    node instanceof Graphics ? node.context.instructions.map(drawing) : null,
    node instanceof Mesh ? [...node.geometry.positions] : null,
    node.children.filter((child) => child.visible).map(read),
  ];
  return JSON.stringify(read(root.getChildByLabel("territories", true)!));
}

/** Everything at or under `root` that shows. */
const shownIn = (root: Container): Container[] =>
  root.visible ? [root, ...root.children.flatMap(shownIn)] : [];

beforeEach(async () => {
  resetStores();
  resetTextureFetch();
  clearTextures();
  armSession();
  await openWith(OPEN_RESULT);
});
afterEach(() => {
  vi.restoreAllMocks();
  setTextureDecoder(null);
  clearTextures();
});

it.each(["near", "far"] as const)("draws the %s border as the galaxy map does", (view) => {
  const drawn = paint(drawnFrom(view));
  expect(paint(drawnFrom(view))).toBe(drawn);

  const look = TerritoryLook.prototype;
  vi.spyOn(look, "fillAlpha").mockReturnValue(0.123);
  expect(paint(drawnFrom(view))).not.toBe(drawn);
  vi.restoreAllMocks();

  vi.spyOn(look, "bandWidths").mockReturnValue({ band: 9, seam: 3 });
  expect(paint(drawnFrom(view))).not.toBe(drawn);
  vi.restoreAllMocks();

  vi.spyOn(regionPainter, "inGameColor").mockReturnValue(0x123456);
  expect(paint(drawnFrom(view))).not.toBe(drawn);
});

it("names the empire over its territory only from afar, as the map does", () => {
  const names = (view: BorderView) => childByLabel(drawnFrom(view), "names");
  expect(names("far").visible).toBe(true);
  expect(shownIn(names("far")).flatMap(drawnText)).toContain("Test Empire");
  expect(names("near").visible).toBe(false);
});

it("gives a long name the same part of a narrow sample as of a wide one", () => {
  const share = (width: number) => {
    const long = { ...EMPIRE, label: "Valmennax Consciousness" };
    const names = childByLabel(drawnFrom("far", long, width), "names");
    return shownIn(names).flatMap(drawnLabels)[0].getBounds().width / width;
  };
  expect(share(163)).toBeCloseTo(share(190), 1);
  expect(share(120)).toBeCloseTo(share(190), 1);
});

/** How far `a` is from `b`, both `0xrrggbb`. */
const apart = (a: number, b: number) =>
  Math.hypot(...[16, 8, 0].map((shift) => ((a >> shift) & 0xff) - ((b >> shift) & 0xff)));

it.each([0x808080, 0x3e3e3e, 0xffffff, 0x1b1b1b, 0xd76423, 0x2e6629, 0x4771b1, 0xc02020, 0xe0d62e])(
  "gives the neighbour a colour that can be told from a border of %i",
  (outline) => {
    const empire = { ...EMPIRE, colors: { outline, fill: outline } };
    const [, neighbour] = [...borderSample(empire, "near").over!.table!.values()];
    expect(apart(neighbour.colors.outline, outline)).toBeGreaterThan(100);
  },
);

it("puts the empire's emblem over its territory", async () => {
  const emblem = new Texture({ source: new Texture().source });
  textureFetch.mode = "views";
  setTextureDecoder(() => Promise.resolve(emblem));
  const names = childByLabel(drawnFrom("far"), "names");
  const drawn = () =>
    shownIn(names).filter((art) => art instanceof Sprite && art.texture === emblem);
  await until(() => expect(drawn()).toHaveLength(1));
  expect(getTextures).toHaveBeenCalledWith(["symbol:pointy/flag_pointy_2.dds"]);
});

it("keeps a sample for each view, so one shows beside the other", () => {
  expect(BORDER_STILLS.near).not.toBe(BORDER_STILLS.far);
});
