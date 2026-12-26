/** Where systems stand on the map: moving, turning and swapping them, and their heights. */
import type { Op } from "../../generated/Op";
import type { HeightsOver } from "../../lib/brush/heightBrush";
import { absoluteHeight, isFlat, relativeHeight } from "../../lib/height";
import { rotationOp } from "../../lib/rotation";
import { applyOp, applySymmetric, systems } from "./editorEdits";
import { useEditorStore } from "../editorStore";
import { useGalaxyStore } from "../galaxyStore";

/** What a bulk height edit does with its value: sets it, or moves each system's height by it. */
export type HeightChange = "set" | "raise" | "lower";

const selected = () => useEditorStore.getState().selection;

/** Moves every selected system by a world offset in one op. */
export async function nudgeSelection(dx: number, dy: number): Promise<boolean> {
  if (selected().length === 0) return false;
  return applySymmetric(() => {
    const moves = selected().flatMap((id) => {
      const s = systems().get(id);
      return s ? [{ system: id, x: s.x + dx, y: s.y + dy }] : [];
    });
    if (moves.length === 0) return null;
    return moves.length === 1
      ? { type: "MoveSystem", ...moves[0] }
      : { type: "MoveSystems", moves };
  });
}

/**
 * Turns the selected systems by `degrees` about `rotatePivot`, else their centroid, clockwise
 * as the map shows it, and with `rotateNebulae` the nebulae inside them, in one edit. Symmetry
 * does not apply.
 */
export function rotateSelection(degrees: number): Promise<boolean> {
  return applyOp(() => rotationOp(useEditorStore.getState(), useGalaxyStore.getState(), degrees));
}

/** Makes `system` and `other` trade places; each place keeps its hyperlanes. Symmetry does not widen it. */
export function swapSystems(system: number, other: number): Promise<boolean> {
  return applyOp({ type: "SwapSystems", system, with: other });
}

/**
 * One op setting each of `ids` to the shown height `to` makes of its own, null when none of them
 * would move. Heights are written absolute; a system with no height stands on the plane.
 */
function heightsOp(ids: Iterable<number>, to: (relative: number, id: number) => number): Op | null {
  const heights = [...ids].flatMap((id) => {
    const system = systems().get(id);
    if (!system) return [];
    const from = relativeHeight(system.height);
    const next = to(from, id);
    return isFlat(next - from) ? [] : [{ system: id, height: absoluteHeight(next) }];
  });
  return heights.length === 0 ? null : { type: "SetSystemHeights", heights };
}

function changed(change: HeightChange, value: number): (relative: number) => number {
  switch (change) {
    case "set":
      return () => value;
    case "raise":
      return (relative) => relative + value;
    case "lower":
      return (relative) => relative - value;
  }
}

/** Sets system `id` to the height the editor shows, 0 on the game's default plane, in one op. */
export function setSystemHeight(id: number, relative: number): Promise<boolean> {
  return applyOp(() => heightsOp([id], () => relative));
}

/**
 * Sets every selected system to the shown height `value`, or raises or lowers each one's own
 * by it, in one op; a system with no height starts from flat.
 */
export function setSelectedHeights(change: HeightChange, value: number): Promise<boolean> {
  return applyOp(() => heightsOp(selected(), changed(change, value)));
}

/** Puts every selected system that is not flat back on the game's default plane, in one op. */
export function flattenSelected(): Promise<boolean> {
  return applyOp(() => heightsOp(selected(), () => 0));
}

/**
 * A height brush stroke as one op: `over` gives each system it moves a shown height, worked out
 * from the heights every edit queued before it has left.
 */
export function sculptHeights(over: HeightsOver): Promise<boolean> {
  return applyOp(() => {
    const heights = over(systems());
    return heightsOp(heights.keys(), (relative, id) => heights.get(id) ?? relative);
  });
}
