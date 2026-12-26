/**
 * Deleting a save's ring world whole: it reads what goes with the ring, asks the user, applies
 * one op, and closes the inspector's pages on what went.
 */
import * as ipc from "../../api/ipc";
import { bodyName } from "../../lib/details/labels";
import { t } from "../../lib/i18n/index";
import {
  DELETE_RING_WORLD,
  deleteRingWorldQuestion,
  ringWorldParts,
  type RingColony,
  type RingWorldParts,
} from "../../lib/megastructures/ringWorldRemoval";
import { confirmDeletion, onlyWay } from "../confirmDeletion";
import { runEdit, settledSystems } from "../editor/editorEdits";
import { useGalaxyStore } from "../galaxyStore";
import { useGameDataStore } from "../gameDataStore";

/** What deleting the ring worlds of `system` takes, with the pages of the colonised segments. */
async function lossOf(system: number): Promise<{ parts: RingWorldParts; colonies: RingColony[] }> {
  const [details] = await ipc.getSystemDetails([system]);
  const parts = ringWorldParts(details, useGameDataStore.getState().megastructureTypes);
  const pages = await Promise.all(parts.colonised.map((id) => ipc.getPlanetPage(id)));
  const names = useGameDataStore.getState().names;
  const colonies = pages.map((page) => ({ planet: bodyName(page, names), page }));
  return { parts, colonies };
}

/** Deletes every ring world of system `pressed` once the user confirms, then shows the system's page. */
export async function deleteRingWorld(pressed: number): Promise<boolean> {
  const [system] = (await settledSystems([pressed])) ?? [];
  if (system === undefined) return false;
  const name = useGalaxyStore.getState().systemName(system);
  return confirmDeletion({
    name,
    unreadable: t("status.deletion.unreadable_ring_world", { name }),
    read: () => lossOf(system),
    question: ({ parts, colonies }) =>
      deleteRingWorldQuestion(name, parts.planets.length, colonies),
    answers: onlyWay(t(DELETE_RING_WORLD)),
    apply: async () => (await runEdit(() => ipc.deleteRingWorld(system))) !== null,
    gone: ({ parts, colonies }) => ({
      planets: parts.planets,
      megastructures: parts.rows,
      colonies: colonies.flatMap(({ page }) => (page.colony === null ? [] : [page.colony.id])),
    }),
    root: { ref: { kind: "system", id: system }, label: name },
  });
}
