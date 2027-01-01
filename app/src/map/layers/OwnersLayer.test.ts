import { BitmapText, type Container, Graphics, Ticker } from "pixi.js";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { CountryNode } from "../../generated/CountryNode";
import type { MapColor } from "../../generated/MapColor";
import type { SystemNode } from "../../generated/SystemNode";
import { countryRegions } from "../../lib/geometry/territory.fixture";
import { SAVE_CAPABILITIES } from "../../lib/capabilities";
import { MARAUDER_COLORS } from "../../lib/visual/ownerColors";
import { EMPHASIS_COLOR } from "../../lib/visual/specialStyle";
import { countryNode } from "../../test/builders";
import { Camera } from "../Camera";
import { VANILLA_BORDER, type RenderContext } from "../RenderContext";
import { CLAN_GLYPH } from "./EmpireLabels";
import { OwnersLayer } from "./OwnersLayer";
import { layerIdsFor, layersFor } from "./registry";
import {
  childByLabel,
  drawOps,
  mapContext,
  stubTextMeasurement,
  mapNode,
  strokes,
  viewport,
} from "./fixture";

stubTextMeasurement();

/** An empire whose view names no map colours, so the map paints it from its palette slot. */
const COUNTRY: CountryNode = countryNode({
  id: 1,
  name: { key: "Country", literal: true, variables: [] },
  name_key: "Country",
  country_type: "custom_empire",
  capital_system: null,
  system_count: 1,
  painted_border: undefined,
  painted_fill: undefined,
});

const OWNED = { ...mapNode(1, 0, "S1"), owner: COUNTRY.id };
const COUNTRIES = new Map([[COUNTRY.id, COUNTRY]]);
const PARAMS = {
  radius: VANILLA_BORDER.system_radius,
  laneHalfWidth: VANILLA_BORDER.hyperlane_thickness / 2,
  ownerlessRadius: VANILLA_BORDER.ownerless_system_radius,
  ownerlessLaneThickness: VANILLA_BORDER.ownerless_hyperlane_thickness,
  reachFactor: VANILLA_BORDER.influence_max_distance_factor,
  ownerlessReachFactor: VANILLA_BORDER.ownerless_influence_max_distance_factor,
};

const PALETTE = new Map<string, MapColor>(
  [
    ["black", "#1b1b1b"],
    ["dark_grey", "#3e3e3e"],
    ["intense_red", "#f1250f"],
    ["intense_blue", "#1e9fdc"],
    ["white", "#ffffff"],
  ].map(([name, map]) => [name, { name, map, flag: map, ship: map }]),
);

const channels = (color: number): number[] => [16, 8, 0].map((shift) => (color >> shift) & 0xff);

/** What the one country's territory looks like: its fill over empty space, and its band. */
function paintOf(layer: OwnersLayer): { fill: number[]; edge: number[] } {
  const territories = childByLabel(layer.container, "territories");
  const fills = childByLabel(territories, "fills");
  const [fill] = fills.children as Graphics[];
  const [edge] = childByLabel(territories, "edges").children as Graphics[];
  const space = channels(0x05070d);
  const band = drawOps(edge).find((op) => op.action === "fill");
  return {
    fill: channels(fill.tint).map((c, i) => c * fills.alpha + space[i] * (1 - fills.alpha)),
    edge: channels(band?.color ?? 0),
  };
}

/** The furthest any channel of `seen` is from `wanted`. */
function miss(seen: number[], wanted: number[]): number {
  return Math.max(...seen.map((c, i) => Math.abs(c - wanted[i])));
}

/** The area of the first hole cut out of the edge's first filled region: the band's inner part. */
function innerArea(edge: Graphics): number {
  const [band] = edge.context.instructions;
  const hole = (band.data as { hole?: { shapePath: { shapePrimitives: { shape: unknown }[] } } })
    .hole;
  const points = (hole?.shapePath.shapePrimitives[0]?.shape as { points?: number[] })?.points;
  if (!points) return 0;
  let sum = 0;
  for (let i = 0, j = points.length - 2; i < points.length; j = i, i += 2) {
    sum += (points[j] + points[i]) * (points[j + 1] - points[i + 1]);
  }
  return Math.abs(sum / 2);
}

/** Every shown piece badge, across the countries. */
function pieceBadges(layer: OwnersLayer): Container[] {
  return (layer.overlay.children as Container[])
    .filter((country) => country.visible)
    .flatMap((country) => (country.children as Container[]).filter((piece) => piece.visible));
}

/** The labels of the shown piece badges. */
function labelsOf(layer: OwnersLayer): BitmapText[] {
  return pieceBadges(layer).flatMap((badge) =>
    badge.children.filter(
      (c): c is BitmapText => c instanceof BitmapText && c.visible && c.text !== CLAN_GLYPH,
    ),
  );
}

/** The fill colour of every territory the layer paints, in the order it holds them. */
function fillColors(layer: OwnersLayer): number[] {
  return childByLabel(childByLabel(layer.container, "territories"), "fills")
    .children.filter((c): c is Graphics => c instanceof Graphics && c.visible)
    .map((g) => g.tint);
}

/** The shown badges, each as the texts its visible children draw. */
function badgesShown(layer: OwnersLayer): string[][] {
  return pieceBadges(layer).map((badge) =>
    badge.children
      .filter((c): c is BitmapText => c instanceof BitmapText && c.visible)
      .map((c) => c.text),
  );
}

/** Whether a fill is the clans', near enough black. */
function isClanFill(color: number): boolean {
  return Math.max(...channels(color)) < 0x20;
}

/** The fill of the clan's territory, by its colour; undefined once there is none shown. */
function clanFill(layer: OwnersLayer): Graphics | undefined {
  return childByLabel(childByLabel(layer.container, "territories"), "fills")
    .children.filter((c): c is Graphics => c instanceof Graphics && c.visible)
    .find((g) => isClanFill(g.tint));
}

/** The first polygon a fill lays down, as the flat `[x, y, …]` its `poly` step was given. */
function outlineOf(fill: Graphics): number[] {
  const instruction = fill.context.instructions[0] as unknown as {
    data: { path: { instructions: Array<{ action: string; data: unknown[] }> } };
  };
  const poly = instruction.data.path.instructions.find((step) => step.action === "poly");
  const points = (poly?.data[0] as Array<number | { x: number; y: number }> | undefined) ?? [];
  return points.flatMap((p) => (typeof p === "number" ? [p] : [p.x, p.y]));
}

/** Whether the first polygon the fill lays down reaches round (`x`, `y`), by ray crossing. */
function covers(fill: Graphics, x: number, y: number): boolean {
  const polygon = outlineOf(fill);
  let inside = false;
  for (let i = 0, j = polygon.length - 2; i < polygon.length; j = i, i += 2) {
    const [xi, yi, xj, yj] = [polygon[i], polygon[i + 1], polygon[j], polygon[j + 1]];
    if (yi > y !== yj > y && x < ((xj - xi) * (y - yi)) / (yj - yi) + xi) inside = !inside;
  }
  return inside;
}

/** A scenario system at (`x`, `y`) with lanes to `to`. */
function scenarioNode(id: number, x: number, y: number, ...to: number[]): SystemNode {
  return {
    ...mapNode(id, x, `S${id}`),
    y,
    lanes: to.map((other) => ({ to: other, length: 10, bridge: false, stale: false })),
  };
}

const SCRIPTED: CountryNode = { ...COUNTRY, id: 7, name_key: "Scripted" };
/** A scripted empire over two linked systems, the second claimed by a day-one event. */
const SEAT = { ...scenarioNode(10, 300, 0, 11), owner: SCRIPTED.id };
const CLAIMED = { ...scenarioNode(11, 330, 0, 10), owner: SCRIPTED.id };
/** Clan 1: a home with a base 20 north and one 25 east. */
const HOME = { ...scenarioNode(1, 0, 0, 2, 3), marauder: { home: 1 } };
const BASE_N = { ...scenarioNode(2, 0, -20, 1), marauder: { base: 1 } };
const BASE_E = { ...scenarioNode(3, 25, 0, 1), marauder: { base: 1 } };
const SCENARIO = [HOME, BASE_N, BASE_E, SEAT, CLAIMED];

function scenarioContext(
  hiddenOwners: Iterable<number>,
  nodes: readonly SystemNode[] = SCENARIO,
): RenderContext {
  return mapContext(nodes, {
    countries: new Map([[SCRIPTED.id, SCRIPTED]]),
    countryName: () => "Scripted",
    border: VANILLA_BORDER,
    hiddenOwners: new Set(hiddenOwners),
  });
}

/** A row of `count` laned systems of the one country, `gap` apart along x from `x0`. */
function row(firstId: number, x0: number, count: number, gap = 60): SystemNode[] {
  return Array.from({ length: count }, (_, i) => {
    const id = firstId + i;
    const lanes = [id - 1, id + 1].filter((to) => to >= firstId && to < firstId + count);
    return { ...scenarioNode(id, x0 + i * gap, 0, ...lanes), owner: COUNTRY.id };
  });
}

describe("an owner's label", () => {
  it("shrinks to its piece when a names update lengthens the text", () => {
    const layer = new OwnersLayer();
    const nodes = row(1, 0, 5);
    let text = "Short";
    const over = { countries: COUNTRIES, hiddenOwners: new Set<number>() };
    layer.rebuild(
      mapContext(nodes, { ...over, countryName: () => text, names: new Map([["a", "1"]]) }),
    );
    const [short] = labelsOf(layer);
    expect(short.text).toBe("Short");
    const shortScale = Math.abs(short.scale.y);

    text = "A much longer empire name than before, long enough to run past the size cap";
    layer.rebuild(
      mapContext(nodes, { ...over, countryName: () => text, names: new Map([["a", "2"]]) }),
    );
    const [long] = labelsOf(layer);
    expect(long.text).toBe(text);
    expect(Math.abs(long.scale.y)).toBeLessThan(shortScale);
    const region = countryRegions(nodes, PARAMS, new Set([COUNTRY.id])).get(COUNTRY.id)!;
    const xs = region[0][0].map((p) => p.x);
    expect(long.width).toBeLessThanOrEqual((Math.max(...xs) - Math.min(...xs)) / 0.88);
  });

  it("labels each separate piece of a territory with its own name", () => {
    const layer = new OwnersLayer();
    const nodes = [...row(1, 0, 3), ...row(10, 1000, 2)];
    layer.rebuild(mapContext(nodes, { countries: COUNTRIES, countryName: () => "Twice" }));
    const labels = labelsOf(layer);
    expect(labels.map((l) => l.text)).toEqual(["Twice", "Twice"]);
    const xs = pieceBadges(layer)
      .map((b) => b.position.x)
      .sort((a, b) => a - b);
    expect(xs[0]).toBeLessThan(200);
    expect(xs[1]).toBeGreaterThan(900);
  });
});

describe("a scenario's territories", () => {
  it("paints one for the scripted empire and one for the clan, in black with a skull badge", () => {
    const layer = new OwnersLayer();
    layer.rebuild(scenarioContext([CLAIMED.id]));
    const colors = fillColors(layer);
    expect(colors).toHaveLength(2);
    expect(colors.filter(isClanFill)).toHaveLength(1);
    const badges = badgesShown(layer);
    expect(badges).toHaveLength(2);
    expect(badges).toContainEqual([CLAN_GLYPH, "Marauder clan 1"]);
    expect(badges).toContainEqual(["Scripted"]);
    const texts = pieceBadges(layer)
      .flatMap((b) => b.children)
      .filter((c): c is BitmapText => c instanceof BitmapText && c.visible);
    const tintOf = (text: string) => texts.find((c) => c.text === text)?.tint;
    expect(tintOf(CLAN_GLYPH)).toBe(MARAUDER_COLORS.outline);
    expect(tintOf("Marauder clan 1")).toBe(MARAUDER_COLORS.outline);
    expect(tintOf("Scripted")).toBe(0xffffff);
  });

  it("is the one layer for the clans: the marauders toggle is menu-only and steers it", () => {
    const capabilities = { ...SAVE_CAPABILITIES, create_systems: true };
    expect(layersFor(capabilities).map((entry) => entry.id)).not.toContain("marauders");
    expect(layerIdsFor(capabilities).has("marauders")).toBe(true);
    expect(layerIdsFor(SAVE_CAPABILITIES).has("marauders")).toBe(false);
  });

  it("hides the clan with the marauders layer and the empire with its own, each on its own", () => {
    const layer = new OwnersLayer();
    layer.rebuild(scenarioContext([CLAIMED.id]));
    layer.setClansShown(false);
    expect(fillColors(layer).map(isClanFill)).toEqual([false]);
    layer.setVisible(false);
    expect(fillColors(layer)).toEqual([]);
    layer.setClansShown(true);
    expect(fillColors(layer).map(isClanFill)).toEqual([true]);
    layer.setVisible(true);
    expect(fillColors(layer)).toHaveLength(2);
  });

  it("says whose territory a point is in, for the territories it shows", () => {
    const layer = new OwnersLayer();
    layer.rebuild(mapContext([OWNED], { countries: COUNTRIES }));
    const inside = { x: OWNED.x, y: OWNED.y };
    expect(layer.ownerAt(inside)).toBe(COUNTRY.id);
    expect(layer.ownerAt({ x: OWNED.x + 400, y: OWNED.y })).toBeNull();
    layer.setVisible(false);
    expect(layer.ownerAt(inside)).toBeNull();
  });

  it("grows the clan with a delta that lanes a base to its home, without a full recompute", () => {
    const loose = { ...BASE_E, lanes: [] };
    const homeAlone = { ...HOME, lanes: HOME.lanes.filter((l) => l.to !== BASE_E.id) };
    const layer = new OwnersLayer();
    layer.rebuild(scenarioContext([], [homeAlone, BASE_N, loose, SEAT, CLAIMED]));
    expect(covers(clanFill(layer)!, BASE_E.x, BASE_E.y)).toBe(false);

    layer.rebuild(scenarioContext([]));
    layer.applyDelta({ systems: [HOME, BASE_E] });
    expect(covers(clanFill(layer)!, BASE_E.x, BASE_E.y)).toBe(true);
  });

  it("emphasises the clan's border while marauders are shown as points of interest", () => {
    const layer = new OwnersLayer();
    layer.rebuild(scenarioContext([]));
    layer.setShownKinds(new Set(["marauder"]));
    const emphases = childByLabel(layer.container, "emphases").children.filter(
      (c): c is Graphics => c instanceof Graphics && drawOps(c).length > 0,
    );
    expect(emphases).toHaveLength(1);
    expect(drawOps(emphases[0]).every((op) => op.color === EMPHASIS_COLOR)).toBe(true);
  });
});

describe("an owner's territory", () => {
  beforeEach(() => {
    vi.stubGlobal("requestAnimationFrame", () => 0);
    vi.stubGlobal("cancelAnimationFrame", () => undefined);
  });
  afterEach(() => vi.unstubAllGlobals());

  // Read off screenshots of 4.6.2, at 0.95, 0.47 and 0.11 of the border shader's distance.
  it.each([
    ["intense_red", "intense_blue", 1.5, [176, 76, 56], [68, 152, 181]],
    ["intense_red", "intense_blue", 3.04, [177, 82, 63], [66, 145, 174]],
    ["intense_red", "intense_blue", 13, [172, 72, 47], [39, 80, 97]],
    ["black", "white", 1.5, [63, 65, 70], [180, 186, 193]],
    ["white", "black", 3.04, [179, 185, 192], [76, 79, 84]],
    ["dark_grey", "white", 13, [90, 94, 98], [99, 103, 107]],
  ])("in %s and %s at scale %d looks as in the game", (border, fill, scale, edge, inside) => {
    const country = { ...COUNTRY, painted_border: border, painted_fill: fill };
    const layer = new OwnersLayer();
    viewport(layer, scale);
    layer.rebuild(
      mapContext([OWNED], { countries: new Map([[country.id, country]]), mapColors: PALETTE }),
    );
    const paint = paintOf(layer);
    expect(miss(paint.edge, edge)).toBeLessThanOrEqual(12);
    expect(miss(paint.fill, inside)).toBeLessThanOrEqual(12);
    layer.destroy();
  });

  it("reaches past its outline with a darker rim, which softens the gap where three meet", () => {
    const layer = new OwnersLayer();
    layer.rebuild(mapContext([OWNED], { countries: COUNTRIES }));
    const territories = childByLabel(layer.container, "territories");
    const [gap] = childByLabel(territories, "gaps").children as Graphics[];
    const [edge] = childByLabel(territories, "edges").children as Graphics[];
    expect(strokes(gap)).toHaveLength(1);
    expect(gap.getLocalBounds().width).toBeGreaterThan(edge.getLocalBounds().width);
    const { edge: band } = paintOf(layer);
    channels(gap.tint).forEach((c, i) => expect(c).toBeLessThan(band[i]));
    layer.destroy();
  });

  it("deepens its fill as the camera pulls back", () => {
    const layer = new OwnersLayer();
    layer.rebuild(mapContext([OWNED], { countries: COUNTRIES }));
    const brightness = (scale: number): number => {
      viewport(layer, scale);
      return Math.max(...paintOf(layer).fill);
    };
    expect(brightness(13)).toBeLessThan(brightness(5));
    expect(brightness(5)).toBeLessThan(brightness(1.5));
    layer.destroy();
  });

  it("narrows its band when the camera closes in, and restrokes the rim over later frames", () => {
    const layer = new OwnersLayer();
    layer.rebuild(mapContext([OWNED], { countries: COUNTRIES }));
    const territories = childByLabel(layer.container, "territories");
    const [edge] = childByLabel(territories, "edges").children as Graphics[];
    const rimWidth = (): number =>
      (edge.context.instructions[2].data as { style: { width: number } }).style.width;
    const inner = innerArea(edge);
    const rim = rimWidth();
    expect(inner).toBeGreaterThan(0);
    const camera = new Camera();
    camera.scale = 4;
    layer.onViewport(camera);
    expect(innerArea(edge)).toBeGreaterThan(inner);
    Ticker.shared.update(performance.now() + 1000);
    expect(rimWidth()).toBeLessThan(rim);
    layer.destroy();
  });

  it("cuts the cell of an unowned system it surrounds out of its fill and bands that hole too", () => {
    const around = Array.from({ length: 6 }, (_, i) => {
      const a = (i * Math.PI) / 3;
      return { ...mapNode(i + 1, 30 * Math.cos(a), `S${i + 1}`), y: 30 * Math.sin(a), owner: 1 };
    });
    const layer = new OwnersLayer();
    layer.rebuild(mapContext([...around, mapNode(7, 0, "Hole")], { countries: COUNTRIES }));
    const territories = childByLabel(layer.container, "territories");
    const [fill] = childByLabel(territories, "fills").children as Graphics[];
    const [edge] = childByLabel(territories, "edges").children as Graphics[];
    const [filled] = fill.context.instructions;
    expect(filled.action).toBe("fill");
    expect((filled.data as { hole?: unknown }).hole).toBeDefined();
    const bands = edge.context.instructions.filter((op) => op.action === "fill");
    expect(bands).toHaveLength(4);
    for (const band of bands) expect((band.data as { hole?: unknown }).hole).toBeDefined();
    expect(strokes(edge)).toHaveLength(2);
  });
});
