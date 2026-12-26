import type { Graphics } from "pixi.js";
import { describe, expect, it } from "vitest";
import { SAVE_CAPABILITIES, SCENARIO_CAPABILITIES } from "../../lib/capabilities";
import type { Request } from "../../lib/geometry/territories";
import { InlineTerritoryClient } from "../../lib/geometry/territoryClient";
import { NO_MARKS, type Marks, type Recipient } from "../../lib/territoryMarks";
import { ALLOWED_COLOR, REFUSED_COLOR } from "../../lib/visual/style";
import { childByLabel, drawOps, mapContext, mapNode, viewport } from "./fixture";
import { strokeUnit, stripePeriod } from "./regionPainter";
import { layerIdsFor, layersFor } from "./registry";
import { TerritoryMarksLayer } from "./TerritoryMarksLayer";

const NODES = [mapNode(0, 0, "A"), mapNode(1, 200, "B"), mapNode(2, 400, "C")];

/** The inline client, answering only when told to, as a worker answers a beat later. */
class DeferredClient extends InlineTerritoryClient {
  readonly held: Request[] = [];

  override send(request: Request): void {
    this.held.push(request);
  }

  answer(): void {
    for (const request of this.held.splice(0)) super.send(request);
  }
}

function layerWith(marks: Marks, client = new InlineTerritoryClient()): TerritoryMarksLayer {
  const layer = new TerritoryMarksLayer(() => client);
  layer.rebuild(mapContext(NODES));
  viewport(layer, 1);
  layer.setTerritoryMarks(marks);
  return layer;
}

interface Painted {
  color: number;
  texture: unknown;
  matrix: { a: number; d: number };
  textureSpace: string;
}

/** How each area filled for `fate` is painted, and the leftmost and rightmost x it reaches. */
function painted(layer: TerritoryMarksLayer, fate: "given" | "unowned") {
  const g = childByLabel(layer.container, fate) as Graphics;
  const fills = g.context.instructions
    .filter(({ action }) => action === "fill")
    .map(({ data }) => (data as unknown as { style: Painted }).style);
  const { minX, maxX } = g.context.bounds;
  return { fills, minX, maxX, ops: drawOps(g).length };
}

describe("the marks on the map", () => {
  it("stripe systems going to an empire green and ones becoming unowned red, the other way", () => {
    const layer = layerWith(
      new Map<number, Recipient>([
        [0, 7],
        [2, "unowned"],
      ]),
    );
    const given = painted(layer, "given");
    const unowned = painted(layer, "unowned");
    expect(given.fills.map((fill) => fill.color)).toEqual([ALLOWED_COLOR]);
    expect(unowned.fills.map((fill) => fill.color)).toEqual([REFUSED_COLOR]);
    expect(given.maxX).toBeLessThan(200);
    expect(unowned.minX).toBeGreaterThan(200);
    const [green] = given.fills;
    const [red] = unowned.fills;
    expect(green.texture).toBe(red.texture);
    expect(green.textureSpace).toBe("global");
    expect(green.matrix.a).toBe(-red.matrix.a);
    expect(green.matrix.d).toBe(red.matrix.d);
  });

  it("trace one area for systems going to different empires", () => {
    const layer = layerWith(
      new Map([
        [0, 7],
        [1, 8],
      ]),
    );
    expect(painted(layer, "given").maxX).toBeGreaterThan(200);
  });

  it("go with the marks, though an answer for them is still to come", () => {
    const client = new DeferredClient();
    const layer = layerWith(new Map([[0, 7]]), client);
    client.answer();
    expect(painted(layer, "given").ops).toBeGreaterThan(0);
    layer.setTerritoryMarks(new Map([[1, 7]]));
    layer.setTerritoryMarks(NO_MARKS);
    expect(painted(layer, "given").ops).toBe(0);
    client.answer();
    expect(painted(layer, "given").ops).toBe(0);
  });

  it("show the latest marks, though an earlier request was never answered", () => {
    const client = new DeferredClient();
    const layer = layerWith(new Map([[0, 7]]), client);
    client.held.length = 0;
    layer.setTerritoryMarks(new Map([[1, 7]]));
    layer.setTerritoryMarks(new Map([[2, 7]]));
    client.answer();
    expect(painted(layer, "given").minX).toBeGreaterThan(200);
  });

  it("start no worker until something is marked, and only the one", () => {
    let started = 0;
    const layer = new TerritoryMarksLayer(() => {
      started++;
      return new InlineTerritoryClient();
    });
    layer.rebuild(mapContext(NODES));
    layer.applyDelta({ systems: [mapNode(0, 5, "A")] });
    expect(started).toBe(0);
    layer.setTerritoryMarks(new Map([[0, 7]]));
    layer.setTerritoryMarks(new Map([[1, 7]]));
    expect(started).toBe(1);
  });

  it("keep their stripes between 24 and 48 pixels at every zoom", () => {
    for (const scale of [0.05, 0.3, 1, 2.7, 12]) {
      const px = stripePeriod(scale) * scale;
      expect(px).toBeGreaterThanOrEqual(24);
      expect(px).toBeLessThan(48);
    }
    const layer = layerWith(new Map([[0, 7]]));
    const before = painted(layer, "given").fills[0].matrix.a;
    viewport(layer, 0.25);
    expect(painted(layer, "given").fills[0].matrix.a).toBeCloseTo(before * 4);
  });

  it("ring each area in its colour on a dark casing, as wide on screen at every zoom", () => {
    const layer = layerWith(
      new Map<number, Recipient>([
        [0, 7],
        [2, "unowned"],
      ]),
    );
    const strokes = (fate: "given" | "unowned") =>
      (childByLabel(layer.container, `${fate}Edge`) as Graphics).context.instructions
        .filter(({ action }) => action === "stroke")
        .map(({ data }) => (data as unknown as { style: { color: number; width: number } }).style);
    expect(strokes("given").map((s) => s.color)).toEqual([0x000000, ALLOWED_COLOR]);
    expect(strokes("unowned").map((s) => s.color)).toEqual([0x000000, REFUSED_COLOR]);
    const [casing, line] = strokes("given");
    expect(casing.width).toBeGreaterThan(line.width);
    viewport(layer, 4);
    expect(strokes("given")[1].width / line.width).toBeCloseTo(strokeUnit(4) / strokeUnit(1));
    layer.setTerritoryMarks(NO_MARKS);
    expect(strokes("given")).toEqual([]);
  });

  it("are drawn over the fills and under the lanes, in a save only, and no menu lists them", () => {
    const ids = layersFor(SAVE_CAPABILITIES).map((entry) => entry.id);
    expect(ids.indexOf("territoryMarks")).toBeGreaterThan(ids.indexOf("owners"));
    expect(ids.indexOf("territoryMarks")).toBeLessThan(ids.indexOf("lanes"));
    expect(layersFor(SCENARIO_CAPABILITIES).map((entry) => entry.id)).not.toContain(
      "territoryMarks",
    );
    expect([...layerIdsFor(SAVE_CAPABILITIES, true)]).not.toContain("territoryMarks");
  });
});
