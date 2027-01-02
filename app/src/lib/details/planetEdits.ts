/**
 * The words a save body's page uses beside its edits, and which bodies a planet list marks as
 * editable. `store/bodies/planetEditAdapter` builds the edits themselves.
 */
import type { ModifierLineView } from "../../generated/ModifierLineView";
import type { PlanetClassView } from "../../generated/PlanetClassView";
import type { StarClassView } from "../../generated/StarClassView";
import { t, type MessageKey } from "../i18n";
import { isStarBody } from "./starBody";

/** Days for an item that never runs out. */
export const PERMANENT = -1;

/** The remove button's hover text on a deposit a station works. */
export const STATION_STAYS: MessageKey = "details.planet_edit.station_stays";

/** The Size field's hover text on a colony. */
export const COLONY_SIZE: MessageKey = "details.planet_edit.colony_size";

/** One effect of a deposit type as the picker words it: a lost district as what it blocks. */
export function effectText(effect: ModifierLineView): string {
  if (effect.key === "planet_max_districts_add" && effect.value < 0) {
    return t("details.planet_edit.blocks_districts", { n: -effect.value });
  }
  return effect.text;
}

/**
 * Why a body's row in a planet list has the Edit chip, as its hover text: a star's type and
 * size, or any other body's name, modifiers and deposits. `null` where bodies cannot be edited.
 */
export function bodyEditHint(
  planetClass: string,
  bodies: boolean,
  planetClasses: ReadonlyMap<string, PlanetClassView>,
  starClasses: ReadonlyMap<string, StarClassView>,
): string | null {
  if (!bodies) return null;
  return isStarBody(planetClass, planetClasses, starClasses)
    ? t("details.planet_edit.star_edit_hint")
    : t("details.planet_edit.planet_edit_hint");
}
