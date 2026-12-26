import { ADDED_THIS_SESSION } from "../../lib/addSystem";
import { t } from "../../lib/i18n";
import { useGalaxyStore } from "../../store/galaxyStore";
import type { Tip } from "../layers/hoverMarks";

/** What the star of a save system added this session says; null for any other, or for none. */
export function addedTip(system: number | null): Tip | null {
  if (system === null) return null;
  const galaxy = useGalaxyStore.getState();
  if (!galaxy.systems.get(system)?.added) return null;
  return { title: `${galaxy.systemName(system)} #${system}`, lines: [t(ADDED_THIS_SESSION)] };
}
