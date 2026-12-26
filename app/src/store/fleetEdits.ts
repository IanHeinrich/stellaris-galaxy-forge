/** Moving a save's fleet to another system, and deleting it once the user confirms. */
import * as ipc from "../api/ipc";
import { arrivalPoint, deleteFleetOp, entryPoint, moveFleetOp } from "../lib/details/fleetMoves";
import { deleteQuestion } from "../lib/details/systemRemoval";
import { t } from "../lib/i18n";
import { confirmDeletion, onlyWay } from "./confirmDeletion";
import { applyOp } from "./editor/editorEdits";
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
