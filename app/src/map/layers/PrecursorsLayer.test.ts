import { BitmapText, Container, Graphics } from "pixi.js";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { SystemNode } from "../../generated/SystemNode";
import type { Request } from "../../lib/geometry/territories";
import { SAVE_CAPABILITIES, SCENARIO_CAPABILITIES } from "../../lib/capabilities";
import { InlineTerritoryClient } from "../../lib/geometry/territoryClient";
import { NO_PRECURSORS, type PrecursorRegions } from "../../lib/precursors";
import { DETAIL_SCALE } from "../../lib/visual/labels";
import { precursorColor } from "../../lib/visual/precursorColors";
import { useMapChromeStore } from "../../store/mapChromeStore";
import { countryNode } from "../../test/builders";
import { VANILLA_BORDER } from "../RenderContext";
import { DrawnPositions } from "../drawnPositions";
import { OwnersLayer } from "./OwnersLayer";
import { LabelBoard } from "./PieceLabels";
import { PrecursorsLayer } from "./PrecursorsLayer";
import { layerIdsFor, layersFor } from "./registry";
import { childByLabel, drawOps, strokes, stubTextMeasurement, viewport } from "./fixture";
import {
  PRECURSOR_NODES as NODES,
  PRECURSOR_REGIONS as REGIONS,
  precursorContext as context,
} from "./precursorFixture";

stubTextMeasurement();

beforeEach(() => {
  useMapChromeStore.setState({ ...useMapChromeStore.getInitialState() });
  vi.stubGlobal("requestAnimationFrame", () => 0);
  vi.stubGlobal("cancelAnimationFrame", () => undefined);
});

afterEach(() => {
  vi.unstubAllGlobals();
});

const CLOSE = DETAIL_SCALE;
const FAR = 0.5;

/** The inline client, counting the regions requests it is sent. */
class CountingClient extends InlineTerritoryClient {
  asked = 0;

  override regions(...args: Parameters<InlineTerritoryClient["regions"]>): void {
    this.asked++;
    super.regions(...args);
  }
}

/** The inline client, answering only when told to, as a worker answers a beat later. */
class DeferredClient extends InlineTerritoryClient {
  private readonly held: Request[] = [];

  override send(request: Request): void {
    this.held.push(request);
  }

  answer(): void {
    for (const request of this.held.splice(0)) super.send(request);
  }
}

function drawn(
  regions: PrecursorRegions,
  hidden: string[] = [],
  scale = CLOSE,
): { layer: PrecursorsLayer; client: CountingClient } {
  const client = new CountingClient();
  const layer = new PrecursorsLayer(new DrawnPositions(), client);
  layer.rebuild(context(regions, hidden));
  viewport(layer, scale);
  return { layer, client };
}

/** Each shown region's edge, by its colour: the widths and alphas it strokes, in order. */
function edges(layer: PrecursorsLayer): Map<number, { width?: number; alpha?: number }[]> {
  const out = new Map<number, { width?: number; alpha?: number }[]>();
  for (const edge of childByLabel(layer.container, "edges").children as Graphics[]) {
    if (!edge.visible) continue;
    const drawnStrokes = strokes(edge);
    out.set(
      drawnStrokes[0].color ?? -1,
      drawnStrokes.map(({ width, alpha }) => ({ width, alpha })),
    );
  }
  return out;
}

/** The colours of the region fills shown. */
function fills(layer: PrecursorsLayer): number[] {
  return (childByLabel(layer.container, "fills").children as Graphics[])
    .filter((fill) => fill.visible)
    .map((fill) => drawOps(fill).find((op) => op.action === "fill")?.color ?? -1);
}

/** How strongly each shown region is filled, by its colour. */
function fillAlphas(layer: PrecursorsLayer): Map<number, number> {
  const shown = (childByLabel(layer.container, "fills").children as Graphics[]).filter(
    (fill) => fill.visible,
  );
  return new Map(
    shown.map((fill) => [
      drawOps(fill).find((op) => op.action === "fill")?.color ?? -1,
      fill.alpha,
    ]),
  );
}

/** How strongly each shown region's edge is drawn, by its colour. */
function edgeAlphas(layer: PrecursorsLayer): Map<number, number> {
  const shown = (childByLabel(layer.container, "edges").children as Graphics[]).filter(
    (edge) => edge.visible,
  );
  return new Map(shown.map((edge) => [strokes(edge)[0].color ?? -1, edge.alpha]));
}

/** Every name shown under `root`, each with its tint. */
function names(root: Container): { text: string; tint: number }[] {
  if (!root.visible) return [];
  if (root instanceof BitmapText) return [{ text: root.text, tint: root.tint }];
  return (root.children as Container[]).flatMap((child) => names(child));
}

/** Where the shown name `text` sits under `root`: its badge's position and the name's scale. */
function nameAt(root: Container, text: string): { x: number; y: number; scale: number } | null {
  if (!root.visible) return null;
  if (root instanceof BitmapText) {
    if (root.text !== text || !root.parent) return null;
    return { x: root.parent.x, y: root.parent.y, scale: Math.abs(root.scale.x) };
  }
  for (const child of root.children as Container[]) {
    const found = nameAt(child, text);
    if (found) return found;
  }
  return null;
}

/** An empire named as the precursor, so over the same systems the two names want the same room. */
const EMPIRE = countryNode({
  id: 1,
  name: { key: "Vultaum", literal: true, variables: [] },
  name_key: "Vultaum",
  capital_system: null,
  system_count: 3,
});

/** Vultaum's region over the empire's three systems. */
const OVER_EMPIRE: PrecursorRegions = {
  legend: [{ ...REGIONS.legend[0], count: 3 }],
  bySystem: new Map(NODES.map((node) => [node.id, ["precursor_1"]])),
  none: 0,
};

/** The empire's and Vultaum's regions over the same systems, each labelled on its board. */
function bothRegions(
  ownersBoard: LabelBoard,
  precursorsBoard = ownersBoard,
): { owners: OwnersLayer; precursors: PrecursorsLayer } {
  const nodes = NODES.map((node) => ({ ...node, owner: EMPIRE.id }));
  const ctx = context(OVER_EMPIRE, [], nodes, {
    countries: new Map([[EMPIRE.id, EMPIRE]]),
    countryName: () => "Vultaum",
  });
  const owners = new OwnersLayer(new InlineTerritoryClient(), ownersBoard);
  const precursors = new PrecursorsLayer(
    new DrawnPositions(),
    new InlineTerritoryClient(),
    precursorsBoard,
  );
  for (const layer of [owners, precursors]) {
    layer.rebuild(ctx);
    viewport(layer, FAR);
  }
  return { owners, precursors };
}

describe("the precursors layer", () => {
  it("moves or drops a soloed region's name that would sit on an empire's, and never moves the empire's", () => {
    const apart = bothRegions(new LabelBoard(), new LabelBoard());
    apart.precursors.setSoloPrecursor("precursor_1");
    const alone = nameAt(apart.precursors.overlay, "Vultaum");
    const empire = nameAt(apart.owners.overlay, "Vultaum");
    expect(alone).not.toBeNull();
    expect(alone).toMatchObject({ x: empire?.x, scale: empire?.scale });

    const board = new LabelBoard();
    const { owners, precursors } = bothRegions(board);
    expect(nameAt(owners.overlay, "Vultaum")).toEqual(empire);
    precursors.setSoloPrecursor("precursor_1");
    expect(nameAt(owners.overlay, "Vultaum")).toEqual(empire);
    expect(nameAt(precursors.overlay, "Vultaum")).not.toEqual(alone);

    owners.setVisible(false);
    expect(nameAt(precursors.overlay, "Vultaum")).toEqual(alone);
  });

  it("outlines, lightly fills and names each region in its colour, overlapping regions all drawn", () => {
    const { layer } = drawn(REGIONS, [], FAR);

    const shown = edges(layer);
    expect([...shown.keys()].sort()).toEqual([precursorColor(0), precursorColor(6)].sort());
    for (const lines of shown.values()) {
      expect(lines).toHaveLength(2);
      expect(lines[0].width).toBeGreaterThan(lines[1].width ?? 0);
    }
    expect(fills(layer).sort()).toEqual([precursorColor(0), precursorColor(6)].sort());
    expect(new Set(fillAlphas(layer).values()).size).toBe(1);
    expect(names(layer.overlay)).toEqual(
      expect.arrayContaining([
        { text: "Vultaum", tint: precursorColor(0) },
        { text: "Zroni", tint: precursorColor(6) },
      ]),
    );
  });

  it("fills and names a soloed region in each piece and thins the others to a hairline", () => {
    const { layer } = drawn(REGIONS, [], FAR);
    layer.setSoloPrecursor("precursor_zroni_1");

    expect(fills(layer)).toEqual([precursorColor(6)]);
    expect(edges(layer).get(precursorColor(6))).toHaveLength(2);
    const others = [...edges(layer).values()].filter((lines) => lines.length === 1);
    expect(others).toHaveLength(1);
    expect(names(layer.overlay)).toEqual([{ text: "Zroni", tint: precursorColor(6) }]);

    layer.setSoloPrecursor(null);
    expect(fills(layer)).toHaveLength(2);
    expect(
      names(layer.overlay)
        .map(({ text }) => text)
        .sort(),
    ).toEqual(["Vultaum", "Zroni"]);
    for (const lines of edges(layer).values()) expect(lines).toHaveLength(2);
  });

  it("names a soloed region whose outline arrives after it was soloed", () => {
    const client = new DeferredClient();
    const layer = new PrecursorsLayer(new DrawnPositions(), client);
    layer.rebuild(context(REGIONS));
    viewport(layer, FAR);
    layer.setSoloPrecursor("precursor_1");
    client.answer();

    expect(fills(layer)).toEqual([precursorColor(0)]);
    expect(names(layer.overlay)).toEqual([{ text: "Vultaum", tint: precursorColor(0) }]);
  });

  it("draws a soloed region that is hidden as if nothing were soloed", () => {
    const { layer } = drawn(REGIONS, ["precursor_zroni_1"]);
    layer.setSoloPrecursor("precursor_zroni_1");

    expect(fills(layer)).toEqual([precursorColor(0)]);
    expect([...edges(layer).keys()]).toEqual([precursorColor(0)]);
    expect(edges(layer).get(precursorColor(0))).toHaveLength(2);
  });

  it("hides a region without tracing the regions again", () => {
    const { layer, client } = drawn(REGIONS);
    expect(client.asked).toBe(1);

    layer.rebuild(context(REGIONS, ["precursor_1"]));
    expect([...edges(layer).keys()]).toEqual([precursorColor(6)]);
    layer.rebuild(context(REGIONS));
    expect(edges(layer).size).toBe(2);
    expect(client.asked).toBe(1);
  });

  it("traces again when the precursors change or a system moves, and not for a rename", () => {
    const { layer, client } = drawn(REGIONS);
    const copy: PrecursorRegions = { ...REGIONS, bySystem: new Map(REGIONS.bySystem) };
    layer.rebuild(context(copy));
    expect(client.asked).toBe(1);

    const renamed: SystemNode = { ...NODES[2], name: { key: "Kel", literal: true, variables: [] } };
    layer.applyDelta({ systems: [renamed] });
    expect(client.asked).toBe(1);

    const moved: SystemNode = { ...NODES[2], x: 200 };
    layer.rebuild(context(copy, [], [NODES[0], NODES[1], moved]));
    layer.applyDelta({ systems: [moved] });
    expect(client.asked).toBe(2);

    const regrouped: PrecursorRegions = {
      ...REGIONS,
      legend: [{ ...REGIONS.legend[0], count: 1 }, REGIONS.legend[1]],
      bySystem: new Map([[1, ["precursor_1", "precursor_zroni_1"]]]),
      none: 2,
    };
    layer.rebuild(context(regrouped, [], [NODES[0], NODES[1], moved]));
    expect(client.asked).toBe(3);
  });

  it("traces again when the border defines change", () => {
    const { layer, client } = drawn(REGIONS);
    const border = { ...VANILLA_BORDER, system_radius: 50 };
    layer.rebuild(context(REGIONS, [], NODES, { border }));
    expect(client.asked).toBe(2);
    layer.rebuild(context(REGIONS, [], NODES, { border }));
    expect(client.asked).toBe(2);
  });

  it("takes a precursor's new name without tracing the regions again", () => {
    const { layer, client } = drawn(REGIONS, [], FAR);
    layer.setSoloPrecursor("precursor_1");
    const renamed: PrecursorRegions = {
      ...REGIONS,
      legend: [{ ...REGIONS.legend[0], name: "Vultaum Star Assembly" }, REGIONS.legend[1]],
    };
    layer.rebuild(context(renamed));

    expect(client.asked).toBe(1);
    expect(names(layer.overlay)).toEqual([
      { text: "Vultaum Star Assembly", tint: precursorColor(0) },
    ]);
  });

  it("keeps its regions while the layer is off, and does not trace them again when it comes back", () => {
    const { layer, client } = drawn(REGIONS);
    layer.rebuild(context(NO_PRECURSORS));
    expect(edges(layer).size).toBe(0);

    layer.rebuild(context(REGIONS));
    expect(edges(layer).size).toBe(2);
    expect(client.asked).toBe(1);
  });

  it("draws nothing until the install's precursors are known", () => {
    const { layer, client } = drawn(NO_PRECURSORS);
    expect(edges(layer).size).toBe(0);
    expect(client.asked).toBe(0);
  });

  it("lists a hovered system's precursors, or says it is in none", () => {
    const { layer } = drawn(REGIONS);
    const tooltip = () => useMapChromeStore.getState().tooltip;

    layer.setHovered(1);
    expect(tooltip()).toMatchObject({
      title: "Both",
      lines: [{ label: "Precursors", value: "Vultaum, Zroni" }],
    });
    layer.setHovered(2);
    expect(tooltip()).toMatchObject({ title: "Neither", lines: ["No precursor"] });

    layer.setVisible(false);
    expect(tooltip()).toBeNull();
    layer.setVisible(true);
    layer.setHovered(null);
    expect(tooltip()).toBeNull();
  });

  it("brings the regions under the pointer to the front and names them in the legend's order", () => {
    const { layer } = drawn(REGIONS);
    const tooltip = () => useMapChromeStore.getState().tooltip;
    const vultaum = precursorColor(0);
    const zroni = precursorColor(6);
    const resting = fillAlphas(layer).get(vultaum) ?? 0;

    layer.setHoverPoint({ x: 10, y: 0 });
    expect(tooltip()).toMatchObject({ title: "Vultaum · Zroni", lines: [] });
    expect(fillAlphas(layer).get(vultaum)).toBeGreaterThan(resting);
    expect(fillAlphas(layer).get(zroni)).toBeGreaterThan(resting);

    layer.setHoverPoint({ x: -10, y: 0 });
    expect(tooltip()).toMatchObject({ title: "Vultaum" });
    expect(fillAlphas(layer).get(zroni)).toBeLessThan(resting);
    expect(edgeAlphas(layer).get(zroni)).toBeLessThan(1);
    expect(edgeAlphas(layer).get(vultaum)).toBe(1);

    layer.setHoverPoint({ x: 30, y: 0 });
    expect(tooltip()).toBeNull();
    expect([...fillAlphas(layer).values()]).toEqual([resting, resting]);
    expect([...edgeAlphas(layer).values()]).toEqual([1, 1]);

    layer.setHoverPoint({ x: 10, y: 0 });
    layer.setHoverPoint(null);
    expect(tooltip()).toBeNull();
    expect([...fillAlphas(layer).values()]).toEqual([resting, resting]);
  });

  it("leaves a hovered system's tooltip and another part of the map's in place", () => {
    const { layer } = drawn(REGIONS);
    const chrome = () => useMapChromeStore.getState();

    layer.setHovered(1);
    layer.setHoverPoint({ x: 10, y: 0 });
    expect(chrome().tooltip).toMatchObject({ title: "Both" });
    layer.setHovered(null);
    expect(chrome().tooltip).toMatchObject({ title: "Vultaum · Zroni" });

    chrome().showTooltip({ x: 0, y: 0, title: "Waystation", lines: [] });
    layer.setHoverPoint({ x: -10, y: 0 });
    expect(chrome().tooltip).toMatchObject({ title: "Waystation" });
    chrome().hideTooltip();
    layer.setHoverPoint({ x: -12, y: 0 });
    expect(chrome().tooltip).toMatchObject({ title: "Vultaum" });

    layer.setVisible(false);
    expect(chrome().tooltip).toBeNull();
  });

  it("is drawn above the empires and under the lanes", () => {
    const order = layersFor(SAVE_CAPABILITIES).map((entry) => entry.id);
    expect(order.indexOf("precursors")).toBe(order.indexOf("owners") + 1);
    expect(order.indexOf("precursors")).toBeLessThan(order.indexOf("lanes"));
  });

  it("is listed for a save once the install is read, and never for a scenario", () => {
    expect(layerIdsFor(SAVE_CAPABILITIES, true).has("precursors")).toBe(true);
    expect(layerIdsFor(SAVE_CAPABILITIES, false).has("precursors")).toBe(false);
    expect(layerIdsFor(SCENARIO_CAPABILITIES, true).has("precursors")).toBe(false);
  });
});
