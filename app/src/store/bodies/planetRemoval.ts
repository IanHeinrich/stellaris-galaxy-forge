/**
 * Deleting a save body and removing its colony: each asks the user first, applies one op, and
 * closes the inspector's pages on what went.
 */
import * as ipc from "../../api/ipc";
import type { PlanetPage } from "../../generated/PlanetPage";
import { bodyName } from "../../lib/details/labels";
import { t } from "../../lib/i18n/index";
import {
  deleteLabel,
  deleteOp,
  deleteQuestion,
  REMOVE_COLONY,
  removeColonyOp,
  removeColonyQuestion,
} from "../../lib/details/planetRemoval";
import { confirmDeletion, onlyWay, Unreadable } from "../confirmDeletion";
import { applyOp } from "../editor/editorEdits";
import { useGameDataStore } from "../gameDataStore";

/** The pages of `page`'s moons; a moon that can't be read fails the read, naming it. */
async function moonPages(page: PlanetPage, name: string): Promise<PlanetPage[]> {
  const read = await Promise.allSettled(page.moons.map((m) => ipc.getPlanetPage(m.id)));
  return read.map((result, i) => {
    if (result.status === "fulfilled") return result.value;
    const moon = bodyName(page.moons[i], useGameDataStore.getState().names);
    throw new Unreadable(t("status.deletion.unreadable_moon", { moon, name }), result.reason);
  });
}

/** Deletes body `planet`, named `name`, with its moons, once the user confirms. */
export function deletePlanet(planet: number, name: string, moon: boolean): Promise<boolean> {
  return confirmDeletion({
    name,
    unreadable: t("status.deletion.unreadable", { name }),
    async read() {
      const page = await ipc.getPlanetPage(planet);
      return { page, moons: await moonPages(page, name) };
    },
    question({ page, moons }) {
      const colonised = moons.filter((body) => body.colony !== null).length;
      return deleteQuestion(page, name, moon, colonised);
    },
    answers: onlyWay(deleteLabel(moon ? "moon" : "planet")),
    apply: () => applyOp(deleteOp(planet)),
    gone({ page, moons }) {
      const colonies = [page, ...moons].flatMap((body) =>
        body.colony === null ? [] : [body.colony.id],
      );
      return { planets: [planet, ...page.moons.map((m) => m.id)], colonies };
    },
  });
}

/** Removes the colony on body `planet`, named `name`, once the user confirms; the body stays. */
export function removeColony(planet: number, name: string): Promise<boolean> {
  return confirmDeletion({
    name,
    unreadable: t("status.deletion.unreadable_colony", { name }),
    read: () => ipc.getPlanetPage(planet),
    question: (page) => (page.colony === null ? null : removeColonyQuestion(page, name)),
    answers: onlyWay(t(REMOVE_COLONY)),
    apply: () => applyOp(removeColonyOp(planet)),
    gone: (page) => ({ colonies: page.colony === null ? [] : [page.colony.id] }),
  });
}
