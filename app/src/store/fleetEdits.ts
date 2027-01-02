/** Moving a save's fleet to another system, and deleting it once the user confirms. */
import * as ipc from "../api/ipc";
import {
  arrivalPoint,
  deleteFleetOp,
  deleteFleetsOp,
  entryPoint,
  moveFleetOp,
} from "../lib/details/fleetMoves";
import { deleteQuestion } from "../lib/details/systemRemoval";
import { messageText, msg, t } from "../lib/i18n";
import { confirmDeletion, onlyWay } from "./confirmDeletion";
import { applyOp } from "./editor/editorEdits";
import { useGalaxyStore } from "./galaxyStore";
import { sceneSystem, useSceneStore } from "./sceneStore";

/**
 * Moves fleet `id`, named `name`, from system `from`, or from hyperspace for null, to system `to`.
 * In a system view, the view follows it there. Answers whether it moved.
 */
export async function moveFleetToSystem(
  id: number,
  name: string,
  from: number | null,
  to: number,
): Promise<boolean> {
  const applied = await applyOp(async () => {
    const details = await ipc.getSystemDetails(from === null ? [to] : [from, to]);
    const innerRadius = details.find((d) => d.id === to)?.inner_radius ?? null;
    if (from === null) return moveFleetOp(id, to, entryPoint(innerRadius));
    const at = details.find((d) => d.id === from)?.fleets_present.find((f) => f.id === id)?.at;
    if (at === undefined) return null;
    return moveFleetOp(id, to, arrivalPoint(at, innerRadius));
  });
  if (applied && sceneSystem() !== null) useSceneStore.getState().goToFleet(to, id, name);
  return applied;
}

/**
 * Moves fleets `ids` from system `from` to system `to` in one edit, each to the same place about
 * its centre, and goes there with them selected.
 */
export async function moveFleetsToSystem(
  ids: readonly number[],
  from: number,
  to: number,
): Promise<boolean> {
  const applied = await applyOp(async () => {
    const details = await ipc.getSystemDetails([from, to]);
    const innerRadius = details.find((d) => d.id === to)?.inner_radius ?? null;
    const present = details.find((d) => d.id === from)?.fleets_present ?? [];
    const ops = present.flatMap(({ id, at }) =>
      at !== undefined && ids.includes(id)
        ? [moveFleetOp(id, to, arrivalPoint(at, innerRadius))]
        : [],
    );
    if (ops.length === 0) return null;
    const fleets = msg("counts.fleet", { n: ops.length });
    const system = useGalaxyStore.getState().systemName(to);
    return { type: "Batch", description: msg("ops.moved_fleets", { fleets, to: system }), ops };
  });
  if (applied) useSceneStore.getState().goToFleets(to, ids);
  return applied;
}

/** Deletes fleet `id`, named `name`, once the user confirms what goes with it. */
export function deleteFleet(id: number, name: string): Promise<boolean> {
  const op = deleteFleetOp(id);
  return confirmDeletion({
    name,
    read: () => ipc.describeOp(op),
    question: (description) => deleteQuestion(description, name),
    answers: onlyWay(t("details.removal.delete_fleet")),
    apply: () => applyOp(op),
    gone: () => ({ fleets: [id] }),
  });
}

/** Deletes fleets `ids` in one edit, once the core would delete each and the user confirms. */
export function deleteFleets(ids: readonly number[]): Promise<boolean> {
  const fleets = msg("counts.fleet", { n: ids.length });
  const what = t("ops.delete", { what: fleets });
  return confirmDeletion({
    name: messageText(fleets),
    read: () => Promise.all(ids.map((id) => ipc.describeOp(deleteFleetOp(id)))),
    question: () => ({
      title: t("ops.delete_question", { what }),
      text: [t("details.removal.goes.fleets")],
    }),
    answers: onlyWay(what),
    apply: () => applyOp(deleteFleetsOp(ids)),
    gone: () => ({ fleets: [...ids] }),
  });
}
