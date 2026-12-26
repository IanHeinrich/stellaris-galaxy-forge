/** A save's pre-FTL civilisations: their removal, and the confirm it asks. */
import type { CountryNode } from "../../generated/CountryNode";
import type { Op } from "../../generated/Op";
import { t, type MessageKey } from "../i18n";

export const REMOVE_CIVILISATION: MessageKey = "details.removal.remove_civilisation";
export const AGES_NEED_GAME_DATA: MessageKey = "details.pre_ftl.needs_game_data";

/** Takes civilisation `country` out of the galaxy and leaves its planet as it is. */
export function removeCivilisationOp(country: number): Op {
  return { type: "DeletePreFtl", country, leave: { kind: "planet" } };
}

/**
 * What its planet can become: a tomb world by choice, or only what it is, since the planet can't
 * be one or since the game data that says how is not loaded.
 */
export type CivilisationLeaves = "choice" | "planet" | "unread";

/** The confirm for removing civilisation `name`. */
export function removeCivilisationQuestion(name: string, leaves: CivilisationLeaves): string {
  const questions: Record<CivilisationLeaves, MessageKey> = {
    choice: "details.removal.remove_civilisation_choice",
    planet: "details.removal.remove_civilisation_planet",
    unread: "details.removal.remove_civilisation_unread",
  };
  return t(questions[leaves], { name });
}

/** The two ways its planet can be left, as the confirm's buttons name them. */
export function civilisationWays(): readonly [string, string] {
  return [t("details.removal.leave_planet"), t("details.removal.leave_tomb_world")];
}

/** The civilisations whose homeworld is in one of `systems`. */
export function civilisationsIn(
  systems: readonly number[],
  countries: ReadonlyMap<number, CountryNode>,
): CountryNode[] {
  const within = new Set(systems);
  return [...countries.values()].filter(
    ({ preftl_age, capital_system }) =>
      preftl_age !== undefined && capital_system !== null && within.has(capital_system),
  );
}
