/** Hyperlanes among the selected systems and between them and a target: adding, cutting, preventing. */
import type { Op } from "../../generated/Op";
import { pairOf, type Pair } from "../../lib/geometry/pairs";
import { applyOp, applySymmetric, applyWidened, systems, withTrackedSystem } from "./editorEdits";
import { useEditorStore } from "../editorStore";
import { canEdit } from "../fileSessionStore";
import {
  linkedPairs,
  linkedSystems,
  linkedTo,
  meshLanes,
  preventedTo,
  staleLaneCount,
  unlinkedPairs,
  unlinkedTo,
  unpreventedTo,
} from "../galaxyStore";
import { useMapChromeStore } from "../mapChromeStore";
import { allowOp, preventOp } from "./symmetricEdits";

/** Above this many selected systems "connect to each other" gives way to the mesh. */
export const CONNECT_ALL_MAX = 5;

const selected = () => useEditorStore.getState().selection;

/**
 * Applies what `build` makes of the selection and of `target` as both stand once the edits
 * queued before it have landed, widened under the global symmetry by `apply`, or by `build`
 * itself when `apply` is `applyWidened`.
 */
function toTarget(
  target: number,
  build: (target: number, selection: number[]) => Op | null,
  apply = applySymmetric,
): Promise<boolean> {
  return withTrackedSystem(target, (tracked) =>
    apply(() => (tracked.id === null ? null : build(tracked.id, selected()))),
  );
}

function addPairs(pairs: readonly Pair[]): Op | null {
  const lanes = pairs.map(([a, b]) => ({ a, b, bridge: false }));
  return lanes.length === 0 ? null : { type: "AddLanePairs", lanes };
}

/** Adds a lane between every unlinked pair of selected systems, up to `CONNECT_ALL_MAX` of them. */
export async function connectSelected(): Promise<boolean> {
  if (selected().length > CONNECT_ALL_MAX) return false;
  return applySymmetric(() =>
    selected().length > CONNECT_ALL_MAX ? null : addPairs(unlinkedPairs(systems(), selected())),
  );
}

/** Adds the missing lanes of the mesh over the selected systems at the chrome's `laneDensity`. */
export async function connectSelectedMesh(): Promise<boolean> {
  const chrome = useMapChromeStore.getState();
  const { laneDensity, laneIslands } = chrome;
  const connected = await applySymmetric(() =>
    addPairs(meshLanes(systems(), selected(), laneDensity, laneIslands)),
  );
  chrome.setLanePreview(null);
  return connected;
}

/** Adds a lane from `target` to every selected system not yet linked to it. */
export function connectSelectedTo(target: number): Promise<boolean> {
  return toTarget(target, (from, selection) => {
    const to = unlinkedTo(systems(), from, selection).map((id): [number, boolean] => [id, false]);
    return to.length === 0 ? null : { type: "AddLanes", from, to };
  });
}

/** Cuts every lane between two selected systems. */
export function cutLanesBetweenSelected(): Promise<boolean> {
  return applySymmetric(() => {
    const lanes = linkedPairs(systems(), selected());
    return lanes.length === 0 ? null : { type: "RemoveLanePairs", lanes };
  });
}

/** Cuts every lane between `target` and a selected system. */
export function cutLanesToSelected(target: number): Promise<boolean> {
  return toTarget(target, (from, selection) => {
    const to = linkedTo(systems(), from, selection);
    return to.length === 0 ? null : { type: "RemoveLanes", from, to };
  });
}

/**
 * Prevents a lane between each pair and, under the global symmetry, each counterpart pair, as
 * one edit; a lane standing between any of them is cut first.
 */
export function preventLanes(pairs: readonly Pair[]): Promise<boolean> {
  return applyWidened(() => preventOp(pairs, true));
}

/** Prevents a lane between `target` and every selected system not kept from it yet. */
export function preventLanesToSelected(target: number): Promise<boolean> {
  return toTarget(
    target,
    (from, selection) =>
      preventOp(
        unpreventedTo(systems(), from, selection).map((id) => pairOf(from, id)),
        true,
      ),
    applyWidened,
  );
}

/** Allows a lane again between `target` and every selected system kept from it. */
export function allowLanesToSelected(target: number): Promise<boolean> {
  return toTarget(
    target,
    (from, selection) =>
      allowOp(preventedTo(systems(), from, selection).map((id) => pairOf(from, id))),
    applyWidened,
  );
}

/** Cuts every lane of every selected system. */
export function isolateSelected(): Promise<boolean> {
  return applySymmetric(() => {
    const ids = linkedSystems(systems(), selected());
    return ids.length === 0 ? null : { type: "IsolateSystems", systems: ids };
  });
}

/** Sets every lane touching a selected system to `floor(distance)` where it differs. */
export async function resetSelectedLaneLengths(): Promise<boolean> {
  if (!canEdit("lane_lengths")) return false;
  return applyOp(() => {
    const ids = selected();
    return staleLaneCount(systems(), ids) === 0
      ? null
      : { type: "NormaliseLaneLengths", systems: ids };
  });
}
