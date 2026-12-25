import { Graphics } from "pixi.js";
import { describe, expect, it } from "vitest";
import { SAVE_CAPABILITIES } from "../../lib/capabilities";
import { NO_PRECURSOR, NO_PRECURSORS, type PrecursorRegions } from "../../lib/empires/precursors";
import { DETAIL_SCALE } from "../../lib/visual/labels";
import { DEFAULT_LAYERS, defaultLayers } from "../../lib/visual/layerIds";
import { NO_PRECURSOR_COLOR, precursorColor } from "../../lib/visual/precursorColors";
import { DrawnPositions } from "../drawnPositions";
import { layerShown } from "../layerVisibility";
import { PrecursorRingsLayer } from "./PrecursorRingsLayer";
import { LAYER_REGISTRY, layerIdsFor } from "./registry";
import { strokes, viewport } from "./fixture";
import { PRECURSOR_REGIONS, precursorContext } from "./precursorFixture";

function drawn(regions: PrecursorRegions, hidden: string[] = []): PrecursorRingsLayer {
  const layer = new PrecursorRingsLayer(new DrawnPositions());
  layer.rebuild(precursorContext(regions, hidden));
  viewport(layer, DETAIL_SCALE);
  return layer;
}

/** What each shown ring round the system at `x` strokes: its colour, and arc or whole ring. */
function ringsAt(layer: PrecursorRingsLayer, x: number): { color?: number; shape: string }[] {
  const rings = layer.container.children.flatMap((batch) => batch.children);
  return rings
    .filter((ring): ring is Graphics => ring instanceof Graphics && ring.visible && ring.x === x)
    .map((ring) => {
      const [stroke] = strokes(ring);
      return { color: stroke.color, shape: stroke.steps.includes("arc") ? "arc" : "ring" };
    });
}

describe("the precursor rings layer", () => {
  it("rings a system in its precursor's colour and one in none in grey, close up only", () => {
    const layer = drawn(PRECURSOR_REGIONS);

    expect(layer.container.renderable).toBe(true);
    expect(ringsAt(layer, 0)).toEqual([{ color: precursorColor(0), shape: "ring" }]);
    expect(ringsAt(layer, 20)).toEqual([{ color: NO_PRECURSOR_COLOR, shape: "ring" }]);

    viewport(layer, DETAIL_SCALE / 4);
    expect(layer.container.renderable).toBe(false);
  });

  it("splits the ring of a system in two regions into one arc per shown precursor", () => {
    const split = ringsAt(drawn(PRECURSOR_REGIONS), 10);
    expect(split).toHaveLength(2);
    expect(split).toEqual(
      expect.arrayContaining([
        { color: precursorColor(0), shape: "arc" },
        { color: precursorColor(6), shape: "arc" },
      ]),
    );

    const layer = drawn(PRECURSOR_REGIONS, ["precursor_zroni_1", NO_PRECURSOR]);
    expect(ringsAt(layer, 10)).toEqual([{ color: precursorColor(0), shape: "ring" }]);
    expect(ringsAt(layer, 20)).toEqual([]);
  });

  it("follows the hidden precursors as the context changes", () => {
    const layer = drawn(PRECURSOR_REGIONS);
    layer.rebuild(precursorContext(PRECURSOR_REGIONS, ["precursor_1"]));

    expect(ringsAt(layer, 0)).toEqual([]);
    expect(ringsAt(layer, 10)).toEqual([{ color: precursorColor(6), shape: "ring" }]);
  });

  it("draws nothing until the install's precursors are known or while the layer is off", () => {
    const layer = drawn(NO_PRECURSORS);
    for (const x of [0, 10, 20]) expect(ringsAt(layer, x)).toEqual([]);
  });

  it("draws where the rings always have, under the issues, once the install is read", () => {
    const order = LAYER_REGISTRY.map((entry) => entry.id);
    expect(order.indexOf("precursorRings")).toBe(order.indexOf("classes") + 1);
    expect(order.indexOf("precursorRings")).toBe(order.indexOf("issues") - 1);
    expect(layerIdsFor(SAVE_CAPABILITIES, true).has("precursorRings")).toBe(true);
    expect(layerIdsFor(SAVE_CAPABILITIES, false).has("precursorRings")).toBe(false);
  });

  it("is off until switched on, and draws only while the Precursors layer is on too", () => {
    const save = defaultLayers("save");
    expect(save.precursorRings).toBe(false);
    expect(DEFAULT_LAYERS.precursorRings).toBe(false);

    const shown = (precursors: boolean, precursorRings: boolean) =>
      layerShown("precursorRings", { ...save, precursors, precursorRings }, SAVE_CAPABILITIES);
    expect(shown(true, false)).toBe(false);
    expect(shown(true, true)).toBe(true);
    expect(shown(false, true)).toBe(false);
  });
});
