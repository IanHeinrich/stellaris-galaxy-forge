/**
 * Giving a save system to an empire, asking first when the owner would have no colony left, or
 * making it unowned.
 */
import { confirm } from "@tauri-apps/plugin-dialog";
import * as ipc from "../api/ipc";
import { t } from "../lib/i18n";
import { templateName } from "../lib/names";
import { useEditorStore } from "./editorStore";
import { useFileSessionStore } from "./fileSessionStore";
import { systemNameOf, useGalaxyStore } from "./galaxyStore";
import { useGameDataStore } from "./gameDataStore";

/** Whether `system` holds every colony of `owner`, which has `colonies` of them. */
async function holdsEveryColony(system: number, owner: number, colonies: number): Promise<boolean> {
  if (colonies === 0) return false;
  const [details] = await ipc.getSystemDetails([system]);
  const here = details?.planets.filter((p) => p.colonised && p.owner === owner).length ?? 0;
  return here >= colonies;
}

/**
 * Gives `system` to `country`, or makes it unowned for null, and answers whether it was done.
 * The core refuses to make a system with a colony unowned, so that asks nothing.
 */
export async function giveSystem(system: number, country: number | null): Promise<boolean> {
  const { systems, countries } = useGalaxyStore.getState();
  const owner = countries.get(systems.get(system)?.owner ?? -1);
  const title = systemNameOf(systems, useGameDataStore.getState().names, system);
  if (country !== null && owner !== undefined) {
    let last: boolean;
    try {
      last = await holdsEveryColony(system, owner.id, owner.colony_count);
    } catch (e) {
      const stem = t("status.handover.unreadable", { name: title });
      const why = ipc.errorMessage(e);
      useFileSessionStore.getState().setError(t("status.deletion.failed", { stem, why }));
      return false;
    }
    const question = t("status.handover.last_colony", {
      system: title,
      empire: templateName(owner),
    });
    if (last && !(await confirm(question, { title, kind: "warning" }))) return false;
  }
  return useEditorStore.getState().applyOp({ type: "SetSystemOwner", system, country });
}
