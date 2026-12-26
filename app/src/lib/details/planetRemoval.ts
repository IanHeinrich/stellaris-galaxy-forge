/**
 * The ops that delete a save body or remove its colony, and what their questions say.
 */
import type { Op } from "../../generated/Op";
import type { PlanetPage } from "../../generated/PlanetPage";
import type { Asking } from "../asking";
import { msg, t, type MessageKey } from "../i18n";

/** What a body in a system's list is, as its Delete names it. */
export type DeletedBody = "planet" | "moon" | "star";

/** The action's name: a moon is deleted as a moon, and a star, which the core refuses, as neither. */
export function deleteLabel(body: DeletedBody): string {
  const labels: Record<DeletedBody, MessageKey> = {
    planet: "details.removal.delete_planet",
    moon: "details.removal.delete_moon",
    star: "details.removal.delete_star",
  };
  return t(labels[body]);
}

export const REMOVE_COLONY: MessageKey = "details.removal.remove_colony";

export function deleteOp(planet: number): Op {
  return { type: "DeleteBody", body: planet };
}

export function removeColonyOp(planet: number): Op {
  return { type: "RemoveColony", body: planet };
}

/** What goes with the colony on `page`, as one clause: its pops, buildings, armies and ring. */
export function colonyParts(page: PlanetPage): string {
  const colony = page.colony;
  if (colony === null) return "";
  const buildings = colony.buildings.length;
  const pops = msg("counts.pop", { n: colony.pops });
  return buildings === 0
    ? t("details.removal.colony_parts", { pops })
    : t("details.removal.colony_parts_built", {
        pops,
        buildings: msg("counts.building", { n: buildings }),
      });
}

/**
 * The question before deleting the body `page` shows, named `name`, with its moons, of which
 * `colonisedMoons` have colonies.
 */
export function deleteQuestion(
  page: PlanetPage,
  name: string,
  moon: boolean,
  colonisedMoons = 0,
): Asking {
  const moons = page.moons.length;
  const what = moons === 0 ? name : t("details.removal.with_moons", { name, n: moons });
  return {
    title: t("details.removal.ask.delete", { what }),
    text: [goes(page, moon, colonisedMoons)],
  };
}

/** What goes with the body `page` shows, as a sentence. */
function goes(page: PlanetPage, moon: boolean, colonisedMoons: number): string {
  const onlyMoon = colonisedMoons === 1 && page.moons.length === 1;
  if (page.colony === null) {
    if (onlyMoon) return t("details.removal.goes.only_moon_colony");
    if (colonisedMoons > 0) return t("details.removal.goes.moon_colonies", { n: colonisedMoons });
    return t(moon ? "details.removal.goes.moon" : "details.removal.goes.planet");
  }
  const parts = colonyParts(page);
  if (onlyMoon) return t("details.removal.goes.colony_and_only_moon", { parts });
  return colonisedMoons === 0
    ? t("details.removal.goes.colony", { parts })
    : t("details.removal.goes.colony_and_moons", { parts, n: colonisedMoons });
}

/** The question before removing the colony on the body `page` shows, named `name`. */
export function removeColonyQuestion(page: PlanetPage, name: string): Asking {
  return {
    title: t("details.removal.ask.remove_colony", { name }),
    text: [t("details.removal.goes.removed_colony", { parts: colonyParts(page) })],
  };
}
