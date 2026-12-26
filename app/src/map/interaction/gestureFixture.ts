/** The click and the targets a galaxy map gesture test drives the model with. */
import { at, recorder } from "../../test/mapIntent";
import type { MapInput, MapIntent, MapModel } from "./MapIntent";

const BRUSH_CALLS = [
  "hoverBrush",
  "beginStroke",
  "extendStroke",
  "commitStroke",
  "cancelStroke",
  "endBrush",
] as const;
const SHAPE_CALLS = ["shapeDrag", "endShapeDrag"] as const;
const TERRITORY_CALLS = ["markSystem", "sweepMarks", "endMarks", "hoverMark"] as const;

/** Only `names` of the recorder's calls, which `calls` keeps. */
function only<K extends keyof MapIntent>(names: readonly K[]) {
  const all = recorder();
  const part = Object.fromEntries(names.map((name) => [name, all[name]])) as Pick<MapIntent, K>;
  return { ...part, calls: all.calls };
}

/** What a brush asks for, and nothing else, recorded. */
export const brushRecorder = () => only(BRUSH_CALLS);
/** What the Shape tool asks for, and nothing else, recorded. */
export const shapeRecorder = () => only(SHAPE_CALLS);
/** What the Territory tool asks for, and nothing else, recorded. */
export const territoryRecorder = () => only(TERRITORY_CALLS);

/** What the Select tool asks for, and nothing else, recorded. */
export function selectRecorder() {
  type Others = (typeof BRUSH_CALLS | typeof SHAPE_CALLS | typeof TERRITORY_CALLS)[number];
  const others: readonly string[] = [...BRUSH_CALLS, ...SHAPE_CALLS, ...TERRITORY_CALLS];
  const names = Object.keys(recorder()).filter(
    (name) => name !== "calls" && !others.includes(name),
  );
  return only(names as Array<Exclude<keyof MapIntent, Others>>);
}

/** A press, a move under the drag threshold and a release at one point. */
export function click(model: MapModel, extra: Partial<MapInput>): void {
  model.handle(at("down", 10, 10, extra));
  model.handle(at("move", 11, 12, extra));
  model.handle(at("up", 11, 12, extra));
}

export const LANE = { a: 1, b: 2 };
export const LANE_EDGE = { kind: "lane", lane: LANE } as const;
export const LINK = { kind: "feLink", anchor: 9, system: 4 } as const;
export const RING = { index: 3, part: "ring" } as const;
export const CENTRE = { index: 3, part: "centre" } as const;
export const HANDLE_X = { index: 3, part: "handle", axis: "x" } as const;
export const HANDLE_Y = { index: 3, part: "handle", axis: "y" } as const;
export const ZONE = { anchor: 9, zone: "ring" } as const;
export const ZONE_PORT = { anchor: 9, zone: "port" } as const;
export const ONE = { kind: "systems", ids: [7] } as const;
export const FROM_ZONE = { kind: "feZone", anchor: 9 } as const;
export const AT_ZONE = { kind: "feZone", anchor: 9, valid: true } as const;
