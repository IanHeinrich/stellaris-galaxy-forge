/**
 * An empire's ethics and civics, changed one at a time. Each edit is made from the government as
 * the edits queued ahead of it leave it, so two quick clicks don't write over each other.
 */
import * as ipc from "../api/ipc";
import type { GovernmentView } from "../generated/GovernmentView";
import type { Op } from "../generated/Op";
import { pickEthic } from "../lib/empires/government";
import { useEditorStore } from "./editorStore";
import { useGameDataStore } from "./gameDataStore";

/** Sends what `change` makes of country `country`'s government; `null` sends nothing. */
function edit(country: number, change: (view: GovernmentView) => Op | null): Promise<boolean> {
  return useEditorStore.getState().applyOp(async () => {
    const view = await ipc.getGovernment(country);
    return view === null ? null : change(view);
  });
}

/** Gives the empire the ethic `key`, in place of the one `pickEthic` says it replaces. */
export function addEthic(country: number, key: string): Promise<boolean> {
  return edit(country, ({ held, ethic_points }) => {
    const defs = useGameDataStore.getState().ethics;
    const def = defs.get(key);
    if (def === undefined || held.ethics.includes(key)) return null;
    const { ethics, over } = pickEthic(held.ethics, def, defs, ethic_points);
    return over === null ? { type: "SetEmpireEthics", country, ethics } : null;
  });
}

/** Takes the ethic `key` off the empire, unless it is its last. */
export function removeEthic(country: number, key: string): Promise<boolean> {
  return edit(country, ({ held }) => {
    const ethics = held.ethics.filter((each) => each !== key);
    if (ethics.length === 0 || ethics.length === held.ethics.length) return null;
    return { type: "SetEmpireEthics", country, ethics };
  });
}

export function addCivic(country: number, civic: string): Promise<boolean> {
  return edit(country, ({ held }) =>
    held.civics.includes(civic) ? null : { type: "AddCivic", country, civic },
  );
}

/**
 * Takes `civic` off the empire, with the council seat it brings where the empire has picked it;
 * nothing where the empire has a seat that may be the civic's.
 */
export function removeCivic(country: number, civic: string): Promise<boolean> {
  return edit(country, ({ held, civics }) => {
    if (!held.civics.includes(civic)) return null;
    const seat = civics.find((each) => each.civic === civic)?.seat;
    if (seat?.kind === "unsure") return null;
    return seat?.kind === "picked"
      ? { type: "RemoveCivic", country, civic, seat: seat.seat }
      : { type: "RemoveCivic", country, civic };
  });
}
