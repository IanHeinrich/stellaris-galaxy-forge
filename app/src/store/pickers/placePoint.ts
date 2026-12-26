import type { Pt } from "../../lib/geometry/pt";

/** The right-clicked point a picker adds a system at. */
export interface PlacePoint {
  /** The world point the system goes at. */
  at: Pt;
  /** The same point in the map area's pixels, which the dialog opens beside. */
  anchor: Pt;
  /** The map area's pixels per world unit about the point, which places the dialog clear of the preview. */
  perUnit: Pt;
}

/** A point of its own copies; without `perUnit` the dialog clears only the point. */
export function placePoint(at: Pt, anchor: Pt, perUnit: Pt = { x: 0, y: 0 }): PlacePoint {
  return { at: { ...at }, anchor: { ...anchor }, perUnit: { ...perUnit } };
}
