/** Pairs of natural wormholes in a save, and a scenario's Paint a Galaxy pairs. */
import * as ipc from "../../api/ipc";
import { nextWormholePair, sharedWormholePair } from "../../lib/scenario/paint";
import { wormholePartnerOf } from "../../lib/wormholes";
import { applyOp, systems } from "./editorEdits";
import { canEdit } from "../fileSessionStore";
import { useGalaxyStore } from "../galaxyStore";

/**
 * Makes `a` and `b` the two ends of a new wormhole pair: in a save a natural wormhole in each,
 * in a scenario a Paint a Galaxy pair numbered past every pair in use.
 */
export function linkWormholePair(a: number, b: number): Promise<boolean> {
  if (canEdit("wormhole_pairs")) {
    return applyOp({ type: "AddWormholePair", a, b }, { layer: "bypasses" });
  }
  return applyOp(
    () => ({ type: "SetWormholePair", a, b, pair: nextWormholePair(systems().values()) }),
    { layer: "day_one_bypasses" },
  );
}

/** Takes the pair `a` and `b` share away from both; nothing when they share none. */
export async function unlinkWormholePair(a: number, b: number): Promise<boolean> {
  if (canEdit("wormhole_pairs")) {
    if (wormholePartnerOf(useGalaxyStore.getState().bypasses, a) !== b) return false;
    return applyOp({ type: "RemoveWormholePair", a, b });
  }
  if (sharedWormholePair(systems(), a, b) === null) return false;
  return applyOp({ type: "SetWormholePair", a, b, pair: null });
}

/**
 * Writes the save's wormhole pair between `a` and `b` again at fresh ids, as one edit, for a pair
 * an editor before 0.27.4 numbered beside a bypass the game wrote.
 */
export async function renumberWormholePair(a: number, b: number): Promise<boolean> {
  if (!canEdit("wormhole_pairs")) return false;
  return applyOp(() => ipc.renumberWormholeOp(a, b));
}
