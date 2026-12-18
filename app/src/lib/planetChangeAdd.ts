/**
 * What the Add megastructure dialog says of a type whose build changes its planet's class or
 * size: the choice to change the planet as the game does or keep it, and what the add changes.
 */
import type { MegastructurePlanetChange } from "../generated/MegastructurePlanetChange";
import type { MegastructureView } from "../generated/MegastructureView";
import { bodyClassName } from "./details/labels";
import { t, type MessageKey } from "./i18n";
import type { MegastructureSpot } from "./megastructurePicks";
import type { Names } from "./names";

export const PLANET_CHANGE_LABEL: MessageKey = "edits.planet_change.label";

/** The change type `type` makes to the planet at `spot`; null for a type that makes none, or off a planet. */
export function planetChangeAt(
  type: MegastructureView | undefined,
  spot: MegastructureSpot,
): MegastructurePlanetChange | null {
  if (type === undefined || spot.kind !== "body" || spot.star) return null;
  return type.planet_change;
}

/** The class a planet becomes, with its size where that changes too: `Gaia World, size 6`. */
function classText(planetClass: string, size: number | null, names: Names): string {
  const name = bodyClassName(planetClass, names);
  return size === null
    ? name
    : t("edits.planet_change.class_size", { class: name, size: String(size) });
}

/** The choice that changes the planet: "Change to Food Giant, as in the game". */
export function changePlanetText(change: MegastructurePlanetChange, names: Names): string {
  if (change.class === null) {
    return t("edits.planet_change.change_to_size", { size: String(change.size ?? "") });
  }
  return t("edits.planet_change.change_to", {
    what: classText(change.class, change.size, names),
  });
}

/** The choice that keeps the planet: "Keep Gas Giant", or "Keep its size" for a size change. */
export function keepPlanetText(
  change: MegastructurePlanetChange,
  planetClass: string | null | undefined,
  names: Names,
): string {
  if (change.class === null) return t("edits.planet_change.keep_size");
  return planetClass
    ? t("edits.planet_change.keep_class", { class: bodyClassName(planetClass, names) })
    : t("edits.planet_change.keep_unknown_class");
}

/** What the dialog says before Add when the planet changes: "Kepler I becomes a Food Giant." */
export function planetChangeNote(
  planet: string,
  change: MegastructurePlanetChange,
  names: Names,
): string {
  if (change.class === null) {
    return t("edits.planet_change.becomes_size", { planet, size: String(change.size ?? "") });
  }
  const what = classText(change.class, change.size, names);
  const key = /^[aeiou]/i.test(what)
    ? "edits.planet_change.becomes_an"
    : "edits.planet_change.becomes_a";
  return t(key, { planet, what });
}

/** What the dialog says before Add when the planet is kept. */
export const PLANET_KEPT_NOTE: MessageKey = "edits.planet_change.kept_note";
