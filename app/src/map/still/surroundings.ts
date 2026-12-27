import type { SystemNode } from "../../generated/SystemNode";
import type { Pt } from "../../lib/geometry/pt";
import type { Segment } from "../../lib/geometry/segments";
import { nodeName } from "../../lib/names";
import { MOST_SPACING } from "../../lib/placement/limits";
import type { SpatialGrid } from "../../lib/spatialGrid";
import type { GalaxySample } from "./SampleGalaxy";

/** How far the nearest system stands from a new one, in pixels. */
const NEAREST_PX = 50;
/** What is kept clear round the new systems, in pixels. */
const EDGE_PX = 30;
/** The pixels to a world unit where no system is near. */
const ALONE = NEAREST_PX / MOST_SPACING;
const MOST_SCALE = 40;

/** Where new systems go, among the systems that stand there. */
export interface NewPlaceInGalaxy {
  /** The point they go at. */
  at: Pt;
  /** The systems as they would stand once added; none while they are not known. */
  added: readonly SystemNode[];
  systems: ReadonlyMap<number, SystemNode>;
  grid: SpatialGrid | null;
  /** The lanes that would join them to the systems near them. */
  planned: readonly Segment[];
}

/**
 * The part of the galaxy round new systems, for a still `width` by `height`: every new one in view,
 * the nearest standing one about `NEAREST_PX` off, a ring round each new one and the name of a single one.
 */
export function surroundings(
  { at, added, systems, grid, planned }: NewPlaceInGalaxy,
  width: number,
  height: number,
): GalaxySample {
  const xs = added.length > 0 ? added.map((s) => s.x) : [at.x];
  const ys = added.length > 0 ? added.map((s) => s.y) : [at.y];
  const [left, right] = [Math.min(...xs), Math.max(...xs)];
  const [top, bottom] = [Math.min(...ys), Math.max(...ys)];
  const centre = { x: (left + right) / 2, y: (top + bottom) / 2 };
  const near = grid?.nearestSystem(at.x, at.y, MOST_SPACING) ?? null;
  const apart = near === null ? 0 : Math.hypot(near.x - at.x, near.y - at.y);
  const scale = Math.min(
    apart > 0 ? NEAREST_PX / apart : ALONE,
    (width - 2 * EDGE_PX) / Math.max(right - left, Number.MIN_VALUE),
    (height - 2 * EDGE_PX) / Math.max(bottom - top, Number.MIN_VALUE),
    MOST_SCALE,
  );
  const shown = new Map<number, SystemNode>();
  // Past the edges too, for the lanes that leave the picture.
  grid?.forEachWithin(centre.x, centre.y, Math.hypot(width, height) / scale, (s) => {
    shown.set(s.id, s);
    for (const { to } of s.lanes) {
      const other = systems.get(to);
      if (other !== undefined) shown.set(to, other);
    }
  });
  for (const system of added) shown.set(system.id, system);
  const [only] = added;
  return {
    systems: [...shown.values()],
    named: new Set(added.length === 1 && nodeName(only.name) !== "" ? [only.id] : []),
    planned,
    marked: added.length > 0 ? added.map(({ x, y }) => ({ x, y })) : [at],
    layers: ["lanes", "systems", "labels"],
    centre,
    scale,
  };
}
