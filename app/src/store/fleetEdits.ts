/** Moving a save's fleet to another system, and deleting it once the user confirms. */
import * as ipc from "../api/ipc";
import { arrivalPoint, deleteFleetOp, moveFleetOp } from "../lib/details/fleetMoves";
import { deleteQuestion } from "../lib/details/systemRemoval";
import { confirmDeletion } from "./confirmDeletion";
import { useEditorStore } from "./editorStore";
import { sceneSystem, useSceneStore } from "./sceneStore";

/**
 * Moves fleet `id`, named `name`, from system `from` to system `to`. In a system view, the view
 * follows it there. Answers whether it moved.
 */
export async function moveFleetToSystem(
  id: number,
  name: string,
  from: number,
  to: number,
): Promise<boolean> {
  const applied = await useEditorStore.getState().applyOp(async () => {
    const details = await ipc.getSystemDetails([from, to]);
    const at = details.find((d) => d.id === from)?.fleets_present.find((f) => f.id === id)?.at;
    if (at === undefined) return null;
    const innerRadius = details.find((d) => d.id === to)?.inner_radius ?? null;
    return moveFleetOp(id, to, arrivalPoint(at, innerRadius));
  });
  if (applied && sceneSystem() !== null) useSceneStore.getState().goToFleet(to, id, name);
  return applied;
}

/** Deletes fleet `id`, named `name`, once the user confirms what goes with it. */
export function deleteFleet(id: number, name: string): Promise<boolean> {
  const op = deleteFleetOp(id);
  return confirmDeletion({
    title: name,
    read: () => ipc.describeOp(op),
    question: deleteQuestion,
    apply: () => useEditorStore.getState().applyOp(op),
    gone: () => ({ fleets: [id] }),
  });
}
