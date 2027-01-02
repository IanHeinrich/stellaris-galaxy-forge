/** What each brush stroke sends, one edit a stroke, and joining the islands it can leave. */
import type { Op } from "../../generated/Op";
import { flagChanges } from "../../lib/brush/flagBrush";
import type { MovesOver } from "../../lib/brush/spread";
import { addFlagOp, removeFlagOp } from "../../lib/gameFlags";
import { joinIslands as lanesJoining } from "../../lib/geometry/joinIslands";
import type { Pair } from "../../lib/geometry/pairs";
import type { Pt } from "../../lib/geometry/pt";
import { msg, t, type MessageRef } from "../../lib/i18n/index";
import { applyOp, systems } from "./editorEdits";
import { useFileSessionStore } from "../fileSessionStore";
import { islandCount, laneGraph, useGalaxyStore } from "../galaxyStore";
import { placeSystems } from "./placeSystems";
import { removeAll } from "./removalEdits";

/**
 * Adds a paint stroke's systems at `points`, numbered from the next free id, and its lanes in
 * one edit; a pair's negative id -k names `points[k - 1]`.
 */
export async function paintStroke(points: readonly Pt[], pairs: readonly Pair[]): Promise<boolean> {
  if (points.length === 0) return false;
  // Numbered in the queue, once any stroke sent before it has landed and taken its ids.
  return applyOp(() => placeSystems({ points, pairs }, msg("ops.painted")));
}

/** Removes the systems an erase stroke swept, in one edit. */
export async function eraseStroke(ids: readonly number[]): Promise<boolean> {
  if (ids.length === 0) return false;
  return applyOp(
    removeAll(ids, msg("ops.erased", { systems: msg("counts.system", { n: ids.length }) })),
  );
}

/** Cuts the lanes an erase or cut stroke swept, in one edit. */
export async function cutLanes(pairs: Pair[]): Promise<boolean> {
  if (pairs.length === 0) return false;
  return applyOp({
    type: "Batch",
    description: msg("ops.cut", { lanes: msg("counts.lane", { n: pairs.length }) }),
    ops: [{ type: "RemoveLanePairs", lanes: pairs }],
  });
}

/** Adds the lanes a connect stroke found between the systems it swept, in one edit. */
export async function connectStroke(pairs: readonly Pair[]): Promise<boolean> {
  if (pairs.length === 0) return false;
  return applyOp(
    addLanes(pairs, msg("ops.connected", { lanes: msg("counts.lane", { n: pairs.length }) })),
  );
}

/**
 * Moves the systems a spread stroke moves over the galaxy as it stands when the edit is
 * queued, symmetric images included, in one edit named for whether it spread them or, with
 * `gather`, gathered them.
 */
export function spreadStroke(over: MovesOver, gather: boolean): Promise<boolean> {
  return applyOp(() => {
    const grid = useGalaxyStore.getState().grid;
    const moves = grid ? over(systems(), grid) : [];
    if (moves.length === 0) return null;
    return {
      type: "Batch",
      description: msg(gather ? "ops.gathered" : "ops.spread", {
        systems: msg("counts.system", { n: moves.length }),
      }),
      ops: [{ type: "MoveSystems", moves }],
    };
  });
}

/**
 * Adds flag `name` to each of the systems `swept` that lacks it over the galaxy as it stands
 * when the edit is queued, or with `remove` takes it off each that has it, in one edit; nothing
 * is sent when none would change.
 */
export function flagStroke(
  name: string,
  swept: readonly number[],
  remove: boolean,
): Promise<boolean> {
  return applyOp(() => {
    const changed = flagChanges(swept, systems(), name, remove);
    if (changed.length === 0) return null;
    const op = remove ? removeFlagOp : addFlagOp;
    const holder = msg("counts.system", { n: changed.length });
    return {
      type: "Batch",
      description: msg(remove ? "ops.removed_flag" : "ops.added_flag", { flag: name, holder }),
      ops: changed.map((system) => op({ kind: "system", system }, name)),
    };
  });
}

/**
 * Links every separate cluster of systems into one with the shortest lanes that cross none,
 * in one edit; nothing is sent when the galaxy is already one piece.
 */
export async function joinIslands(): Promise<boolean> {
  if (islandCount(systems()) <= 1) return false;
  let left = 0;
  const joined = await applyOp(() => {
    const galaxy = systems();
    const before = islandCount(galaxy);
    if (before <= 1) return null;
    const { points, edges } = laneGraph(galaxy);
    const pairs = lanesJoining(points, edges);
    if (pairs.length === 0) throw new Error(t("status.brush.no_join", { n: before }));
    left = before - pairs.length;
    const description =
      left === 1
        ? msg("ops.joined_islands", { islands: msg("counts.island", { n: before }) })
        : msg("ops.joined_islands_with", { lanes: msg("counts.lane", { n: pairs.length }) });
    return addLanes(pairs, description);
  });
  if (joined && left > 1) {
    useFileSessionStore.getState().setNotice(t("status.brush.islands_remain", { n: left }));
  }
  return joined;
}

function addLanes(pairs: readonly Pair[], description: MessageRef): Op {
  return {
    type: "Batch",
    description,
    ops: [{ type: "AddLanePairs", lanes: pairs.map(([a, b]) => ({ a, b, bridge: false })) }],
  };
}
