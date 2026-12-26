import type { Graphics } from "pixi.js";
import type { Pt } from "../../../lib/geometry/pt";

/** Shows `g` at a point, or hides it without one. */
export function placeAt(g: Graphics, at: Pt | null | undefined): void {
  g.visible = Boolean(at);
  if (at) g.position.set(at.x, at.y);
}
