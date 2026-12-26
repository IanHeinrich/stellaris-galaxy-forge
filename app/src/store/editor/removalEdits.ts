/** Deleting what is selected, or systems by id, once the user confirms. */
import * as ipc from "../../api/ipc";
import type { Capabilities } from "../../generated/Capabilities";
import type { Op } from "../../generated/Op";
import type { SystemNode } from "../../generated/SystemNode";
import { addedAmong } from "../../lib/addSystem";
import type { Asking } from "../../lib/asking";
import { documentCapabilities } from "../../lib/capabilities";
import { DELETE_SYSTEM, deleteQuestion, deleteSystemOp } from "../../lib/details/systemRemoval";
import { PairSet } from "../../lib/geometry/pairs";
import { msg, t, type MessageRef } from "../../lib/i18n/index";
import {
  applyOp,
  applySymmetric,
  refused,
  runEdit,
  systems,
  withTrackedSystems,
} from "./editorEdits";
import { useEditorStore, type EditorState, type LaneRef } from "../editorStore";
import { useFileSessionStore } from "../fileSessionStore";
import { useGalaxyStore } from "../galaxyStore";
import { issuesDocument } from "../issuesStore";
import { askToGoOn } from "../questionStore";
import { removeNebula } from "./nebulaEdits";
import { symmetricIds } from "./symmetricEdits";

/**
 * What Delete removes: the selected nebula, the selected lane, the selected systems, the
 * systems of the selection a save added this session, or one system the save already had.
 */
export type Deletable =
  | { kind: "nebula"; index: number }
  | { kind: "lane"; lane: LaneRef }
  | { kind: "systems"; ids: number[] }
  | { kind: "added"; ids: number[] }
  | { kind: "held"; ids: number[] };

/** Removes what `deletableSelection` names, asking first for a nebula or systems. */
export async function deleteSelection(): Promise<boolean> {
  const { selection, selectedLane, selectedNebula } = useEditorStore.getState();
  const target = deletableSelection({ selection, selectedLane, selectedNebula });
  if (target === null) return false;
  switch (target.kind) {
    case "nebula":
      return removeNebula(target.index);
    case "systems":
    case "added":
    case "held":
      return removeSystems(selection);
    case "lane": {
      const { a, b } = target.lane;
      return applySymmetric(
        { type: "RemoveLane", a, b },
        { select: () => ({ gone: "selectedLane" }) },
      );
    }
  }
}

/**
 * Removes what `deletableSystems` takes of `ids` and every lane touching them in one edit, once
 * the user has confirmed: under the global symmetry their counterparts too, and on a save the
 * ones it added, which the core alone checks when the edit runs. One system a save already had
 * is asked about only once the core would delete it, and its refusal shown. The ids are
 * followed through the edits queued before it.
 */
export async function removeSystems(ids: readonly number[]): Promise<boolean> {
  const target = deletableSystems(ids.filter((id) => systems().has(id)));
  if (target === null) return false;
  const held = target.kind === "held";
  const save = target.kind !== "systems";
  const chosen = save ? target.ids : symmetricIds(target.ids);
  const one = held || (ids.length === 1 && chosen.length === 1);
  const what = msg("counts.system", { n: chosen.length });
  const mine = issuesDocument();
  return withTrackedSystems(chosen, async (tracked) => {
    const described = held ? await describedAs(deleteSystemOp(chosen[0])) : null;
    if (refused(described?.refusal ?? null)) return false;
    const said = described?.question ?? null;
    if (mine !== issuesDocument()) return false;
    const yes = one ? t(DELETE_SYSTEM) : t("edits.selection.delete_systems", { systems: what });
    if (!(await askToGoOn(question(chosen, save, one, said), yes))) return false;
    const now = () => tracked.flatMap((t) => t.id ?? []);
    if (save && !one) {
      const removed = await runEdit(async () => {
        const left = now();
        return left.length === 0 ? null : ipc.removeAddedSystems(left);
      });
      return removed !== null;
    }
    return applyOp(() => {
      const left = now();
      if (left.length === 0) return null;
      if (held) return deleteSystemOp(left[0]);
      if (one) return { type: "RemoveSystem", system: left[0] };
      return removeAll(left, msg("ops.deleted", { what }));
    });
  });
}

/**
 * Asks the core once what deleting with `op` would do: its question, null when the
 * description is not a deletion's, or the refusal, or why the core could not be asked.
 */
async function describedAs(op: Op): Promise<{ question: Asking | null; refusal: string | null }> {
  try {
    return { question: deleteQuestion(await ipc.describeOp(op)), refusal: null };
  } catch (e) {
    return { question: null, refusal: ipc.errorMessage(e) };
  }
}

/**
 * Which of `ids` Delete would remove, or null for none: all of them where the document makes
 * and deletes systems, the ones added this session on a document that adds them, or the only
 * one where the document deletes a system it already had.
 */
export function deletableSystems(
  ids: readonly number[],
  capabilities: Capabilities = documentCapabilities(useFileSessionStore.getState()),
  held: ReadonlyMap<number, SystemNode> = systems(),
): Extract<Deletable, { ids: number[] }> | null {
  if (ids.length === 0) return null;
  if (capabilities.create_systems) return { kind: "systems", ids: [...ids] };
  const added = capabilities.added_systems ? addedAmong(held, ids) : [];
  if (added.length > 0) return { kind: "added", ids: added };
  if (!capabilities.delete_systems || ids.length > 1 || !held.has(ids[0])) return null;
  return { kind: "held", ids: [...ids] };
}

/**
 * What Delete would remove, or null for nothing: the selected nebula or lane, or what
 * `deletableSystems` takes of the selection. The Edit menu and the key both ask it.
 */
export function deletableSelection(
  state: Pick<EditorState, "selection" | "selectedLane" | "selectedNebula">,
  capabilities?: Capabilities,
  held?: ReadonlyMap<number, SystemNode>,
): Deletable | null {
  const { selection, selectedLane, selectedNebula } = state;
  if (selectedNebula !== null) return { kind: "nebula", index: selectedNebula };
  if (selectedLane !== null) return { kind: "lane", lane: selectedLane };
  return deletableSystems(selection, capabilities, held);
}

export function canDelete(
  state: EditorState,
  capabilities?: Capabilities,
  held?: ReadonlyMap<number, SystemNode>,
): boolean {
  return deletableSelection(state, capabilities, held) !== null;
}

/**
 * What is asked before deleting `ids`, the added systems of a save when `save`; `one` names the one
 * system asked about, and `said` is the core's question for it when it gave one.
 */
function question(
  ids: readonly number[],
  save: boolean,
  one: boolean,
  said: Asking | null,
): Asking {
  if (one && said !== null) return said;
  return { title: title(ids, save, one), text: [] };
}

function title(ids: readonly number[], save: boolean, one: boolean): string {
  const lanes = distinctLanes(ids);
  if (one) {
    const name = useGalaxyStore.getState().systemName(ids[0]);
    return lanes === 0
      ? t("status.remove.one", { name })
      : t("status.remove.one_with_lanes", { name, n: lanes });
  }
  const what = msg(save ? "counts.added_system" : "counts.system", { n: ids.length });
  return lanes === 0
    ? t("status.remove.many", { systems: what })
    : t("status.remove.many_with_lanes", { systems: what, n: lanes });
}

export function removeAll(ids: readonly number[], description: MessageRef): Op {
  return {
    type: "Batch",
    description,
    ops: [{ type: "RemoveSystems", systems: [...ids] }],
  };
}

/** How many lanes touch at least one of `ids`, each counted once. */
function distinctLanes(ids: readonly number[]): number {
  const lanes = new PairSet();
  for (const id of ids) {
    for (const lane of systems().get(id)?.lanes ?? []) lanes.add(id, lane.to);
  }
  return lanes.size;
}
