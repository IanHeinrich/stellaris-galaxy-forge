/** The galaxy and precursors the precursor layers' tests draw. */
import type { PrecursorRegions } from "../../lib/empires/precursors";
import type { RenderContext } from "../RenderContext";
import { mapContext, mapNode } from "./contextFixture";

export const PRECURSOR_NODES = [
  mapNode(0, 0, "Vultaum only"),
  mapNode(1, 10, "Both"),
  mapNode(2, 20, "Neither"),
];

/** Vultaum round systems 0 and 1, Zroni round 1, and system 2 in no region. */
export const PRECURSOR_REGIONS: PrecursorRegions = {
  legend: [
    { key: "precursor_1", name: "Vultaum", index: 0, count: 2 },
    { key: "precursor_zroni_1", name: "Zroni", index: 6, count: 1 },
  ],
  bySystem: new Map([
    [0, ["precursor_1"]],
    [1, ["precursor_1", "precursor_zroni_1"]],
  ]),
  none: 1,
};

/** A context over `nodes` with these precursors, `hidden` filtered out in the legend. */
export function precursorContext(
  regions: PrecursorRegions,
  hidden: string[] = [],
  nodes = PRECURSOR_NODES,
  over: Partial<RenderContext> = {},
): RenderContext {
  return mapContext(nodes, { precursors: regions, hiddenPrecursors: new Set(hidden), ...over });
}
