/**
 * Deleting a save's megastructure: it reads what goes with the row, asks the user, applies one
 * op, and closes the inspector's pages on what went. A scenario's ruin goes alone, once asked.
 */
import * as ipc from "../../api/ipc";
import { t } from "../../lib/i18n/index";
import type { MegastructureDismantle } from "../../generated/MegastructureDismantle";
import {
  addedThisSession,
  DELETE_MEGASTRUCTURE,
  deleteMegastructureQuestion,
  EMPTY_DISMANTLE,
  megastructureRow,
  removeRuinOp,
  type MegastructureLoss,
} from "../../lib/megastructures/megastructureRemoval";
import { originOf } from "../../lib/megastructures/placedRows";
import { confirmDeletion, onlyWay } from "../confirmDeletion";
import { removePlaced } from "./placedRemoval";
import { runEdit } from "../editor/editorEdits";
import { useGalaxyStore } from "../galaxyStore";
import { useGameDataStore } from "../gameDataStore";

/** What the confirm for deleting megastructure `id` says of it. */
async function lossOf(id: number): Promise<MegastructureLoss> {
  const view = await ipc.getEntity({ kind: "megastructure", id });
  const row = megastructureRow(view.nodes);
  return { row, added: addedThisSession(view), dismantle: dismantleOf(row.kind) };
}

/** What the loaded game data says a megastructure of `kind` takes back when deleted; null without it. */
function dismantleOf(kind: string): MegastructureDismantle | null {
  const gameData = useGameDataStore.getState();
  if (gameData.status !== "ready") return null;
  return gameData.megastructureTypes.get(kind)?.dismantle ?? EMPTY_DISMANTLE;
}

/**
 * Deletes megastructure `id`, named `name`, of `system` (null where no system read lists it),
 * once the user confirms.
 */
export function deleteMegastructure(
  id: number,
  name: string,
  system: number | null,
): Promise<boolean> {
  return confirmDeletion({
    name,
    unreadable: t("status.deletion.unreadable", { name }),
    read: () => lossOf(id),
    question(loss) {
      const where = system === null ? null : useGalaxyStore.getState().systemName(system);
      return deleteMegastructureQuestion(name, where, loss);
    },
    answers: onlyWay(t(DELETE_MEGASTRUCTURE)),
    apply: async () => (await runEdit(() => ipc.deleteMegastructure(id))) !== null,
    gone: () => ({ megastructures: [id] }),
  });
}

/**
 * Takes ruin `id`, named `name`, out of its scenario system `system` (null where no system read
 * lists it), once the user confirms. The pages of it and of every later ruin of the system close,
 * since those ruins move down one id.
 */
export function removeRuin(id: number, name: string, system: number | null): Promise<boolean> {
  return removePlaced({
    id,
    name,
    system,
    origins: (details) => (details?.megastructures ?? []).map(originOf),
    action: t(DELETE_MEGASTRUCTURE),
    op: removeRuinOp(id),
    gone: (ruins) => ({ megastructures: ruins, colonies: [] }),
  });
}
