import type { Container } from "pixi.js";
import type { Camera } from "../../Camera";
import type { SystemContext } from "../context";
import type { SceneTarget } from "../picking";

/** Where a lone cut planet would land: its point, its orbit's radius about the centre, its disc. */
export interface PasteGhost {
  readonly x: number;
  readonly y: number;
  readonly radius: number;
  readonly disc: number;
}

/** Where a click would put what waits for one: a point, or a belt's circle about the centre. */
export type PlaceMark =
  | { readonly kind: "point"; readonly x: number; readonly y: number }
  | { readonly kind: "belt"; readonly radius: number };

/**
 * What the scene marks: what is under the pointer, the body or wormhole selected, the lane
 * clicked, the body a panel's link names while the pointer is on the link, and the planets being
 * moved.
 */
export interface SceneHighlight {
  readonly hover: SceneTarget | null;
  readonly selectedBody: number | null;
  /** The wormhole whose page is on top of the inspector's stack. */
  readonly selectedWormhole: number | null;
  /** The neighbour whose lane was clicked. */
  readonly lane: number | null;
  readonly linkedBody: number | null;
  /** The bodies selected to move, where they are in the system shown. */
  readonly selectedBodies: readonly number[];
  /** The fleets selected in the system shown. */
  readonly selectedFleets: readonly number[];
  /** The bodies cut from the system shown, waiting for a paste. */
  readonly cutBodies: readonly number[];
  /** Where a lone cut planet would land, while the menu that pastes it here is open. */
  readonly pasteGhost: PasteGhost | null;
  /** Where a click would put what waits for one, under the pointer. */
  readonly placeMark: PlaceMark | null;
}

export const NO_HIGHLIGHT: SceneHighlight = Object.freeze({
  hover: null,
  selectedBody: null,
  selectedWormhole: null,
  lane: null,
  linkedBody: null,
  selectedBodies: [],
  selectedFleets: [],
  cutBodies: [],
  pasteGhost: null,
  placeMark: null,
});

/** One drawn aspect of the system scene, derived from the `SystemContext` it is rebuilt with. */
export interface SystemLayer {
  readonly container: Container;
  rebuild(ctx: SystemContext): void;
  onViewport?(cam: Camera): void;
  setHighlighted?(ref: SceneHighlight): void;
  destroy(): void;
}
