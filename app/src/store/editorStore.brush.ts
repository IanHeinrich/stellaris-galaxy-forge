import type { StoreApi } from "zustand";
import * as ipc from "../api/ipc";
import type { Op } from "../generated/Op";
import { flagChanges } from "../lib/brush/flagBrush";
import { addFlagOp, removeFlagOp } from "../lib/gameFlags";
import { joinIslands as lanesJoining } from "../lib/geometry/joinIslands";
import type { Pair } from "../lib/geometry/pairs";
import { msg, t, type MessageRef } from "../lib/i18n";
import { systems, type RunEdit } from "./editorEdits";
import type { EditorState } from "./editorStore";
import { useFileSessionStore } from "./fileSessionStore";
import { islandCount, laneGraph, useGalaxyStore } from "./galaxyStore";
import { removeAll } from "./editorStore.remove";
import { placeSystems } from "./placeSystems";

type BrushActions = Pick<
  EditorState,
  | "paintStroke"
  | "eraseStroke"
  | "cutLanes"
  | "connectStroke"
  | "spreadStroke"
  | "flagStroke"
  | "joinIslands"
>;

export function brushActions(
  _set: StoreApi<EditorState>["setState"],
  get: StoreApi<EditorState>["getState"],
  runEdit: RunEdit,
): BrushActions {
  return {
    async paintStroke(points, pairs) {
      if (points.length === 0) return false;
      // Numbered in the queue, once any stroke sent before it has landed and taken its ids.
      const painted = await runEdit(() =>
        ipc.applyOp(placeSystems({ points, pairs }, msg("ops.painted"))),
      );
      return painted !== null;
    },

    async eraseStroke(ids) {
      if (ids.length === 0) return false;
      return get().applyOp(
        removeAll(ids, msg("ops.erased", { systems: msg("counts.system", { n: ids.length }) })),
      );
    },

    async cutLanes(pairs) {
      if (pairs.length === 0) return false;
      return get().applyOp({
        type: "Batch",
        description: msg("ops.cut", { lanes: msg("counts.lane", { n: pairs.length }) }),
        ops: [{ type: "RemoveLanePairs", lanes: pairs }],
      });
    },

    async connectStroke(pairs) {
      if (pairs.length === 0) return false;
      return get().applyOp(
        addLanes(pairs, msg("ops.connected", { lanes: msg("counts.lane", { n: pairs.length }) })),
      );
    },

    async spreadStroke(over, gather) {
      return get().applyOp(() => {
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
    },

    async flagStroke(name, swept, remove) {
      return get().applyOp(() => {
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
    },

    async joinIslands() {
      if (islandCount(systems()) <= 1) return false;
      const session = useFileSessionStore.getState();
      let left = 0;
      const joined = await get().applyOp(() => {
        const galaxy = systems();
        const before = islandCount(galaxy);
        if (before <= 1) return null;
        const { points, edges } = laneGraph(galaxy);
        const pairs = lanesJoining(points, edges);
        if (pairs.length === 0) {
          session.setError(t("status.brush.no_join", { n: before }));
          return null;
        }
        left = before - pairs.length;
        const description =
          left === 1
            ? msg("ops.joined_islands", { islands: msg("counts.island", { n: before }) })
            : msg("ops.joined_islands_with", { lanes: msg("counts.lane", { n: pairs.length }) });
        return addLanes(pairs, description);
      });
      if (joined && left > 1) {
        session.setNotice(t("status.brush.islands_remain", { n: left }));
      }
      return joined;
    },
  };
}

function addLanes(pairs: readonly Pair[], description: MessageRef): Op {
  return {
    type: "Batch",
    description,
    ops: [{ type: "AddLanePairs", lanes: pairs.map(([a, b]) => ({ a, b, bridge: false })) }],
  };
}
