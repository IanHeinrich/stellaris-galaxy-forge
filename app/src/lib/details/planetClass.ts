/**
 * The Class field of a save planet's page, and of the page of several selected bodies: the
 * classes the planets may take, with the colony and moon rules applied.
 */
import type { PlanetClassRule } from "../../generated/PlanetClassRule";
import type { PlanetClassView } from "../../generated/PlanetClassView";
import { t, type MessageKey } from "../i18n";
import type { GroupedRow } from "./picker";

/** The Class field's hover text. */
export const CLASS_TITLE: MessageKey = "details.class.title";

/** The field's hover text when it changes several planets. */
export const CLASSES_TITLE: MessageKey = "details.class.titles";

/** The line under the field. */
export const CLASS_LOOK_NOTE: MessageKey = "details.class.look_note";

/** The line under the field when it changes several planets. */
export const CLASSES_LOOK_NOTE: MessageKey = "details.class.looks_note";

/** Why the field takes no pick. */
export const CLASSES_NEED_GAME_DATA: MessageKey = "details.class.needs_game_data";
export const CLASS_FIXED: MessageKey = "details.class.fixed";
export const COLONY_CLASS_FIXED: MessageKey = "details.class.colony_fixed";
export const NO_SHARED_CLASS: MessageKey = "details.class.no_shared";

/** The message that says why a planet of `current` cannot change class, or `null` when it can. */
export function classFieldReason(
  current: string,
  colonised: boolean,
  planetClasses: ReadonlyMap<string, PlanetClassView>,
): MessageKey | null {
  if (planetClasses.size === 0) return CLASSES_NEED_GAME_DATA;
  const view = planetClasses.get(current);
  if (view === undefined || view.change === "never") return CLASS_FIXED;
  if (colonised && view.change !== "any") return COLONY_CLASS_FIXED;
  return null;
}

/** What the Class field reads of a body. */
export interface ClassBody {
  class: string;
  colonised: boolean;
  moon: boolean;
}

/** Whether a body may become `view`: a class that changes, open to colonies for a colony, and to moons for a moon. */
function opensTo(view: PlanetClassView, body: ClassBody): boolean {
  if (view.change === "never" || view.look_only === true || view.hidden_model === true) {
    return false;
  }
  if (body.colonised && view.change !== "any") return false;
  return !body.moon || view.moonless !== true;
}

/**
 * The classes a planet of `current` may become: none where it keeps its own, for a colony only
 * those open to colonies, and for a moon none that cannot be one. A class mods only use as a
 * planet's look, or one whose model draws nothing, is never offered. Habitable classes come
 * first, each group by name.
 */
export function classRows(
  current: string,
  colonised: boolean,
  moon: boolean,
  planetClasses: ReadonlyMap<string, PlanetClassView>,
  label: (key: string) => string,
): GroupedRow[] {
  if (classFieldReason(current, colonised, planetClasses) !== null) return [];
  return sharedClassRows([{ class: current, colonised, moon }], planetClasses, label);
}

/**
 * The classes every one of `bodies` may become, as `classRows` offers them to one body. A class
 * all of them have already is left out; one only some have stays, for the rest.
 */
export function sharedClassRows(
  bodies: readonly ClassBody[],
  planetClasses: ReadonlyMap<string, PlanetClassView>,
  label: (key: string) => string,
): GroupedRow[] {
  if (bodies.length === 0) return [];
  return [...planetClasses.values()]
    .filter((c) => bodies.every((b) => opensTo(c, b)))
    .filter((c) => !bodies.every((b) => b.class === c.key))
    .map((c) => ({
      habitable: c.habitable,
      row: {
        key: c.key,
        label: label(c.key),
        group: t(c.habitable ? "details.class.group_habitable" : "details.class.group_other"),
      },
    }))
    .sort(
      (a, b) => Number(b.habitable) - Number(a.habitable) || a.row.label.localeCompare(b.row.label),
    )
    .map(({ row }) => row);
}

/**
 * The warning under a Class field for several bodies that names each colony and moon whose own
 * rule leaves a class out of the list the others would share: "Fewer classes: Meissa I is
 * colonised. Meissa IIa is a moon." `null` where none narrows it.
 */
export function fewerClassesWarning(
  bodies: readonly (ClassBody & { name: string })[],
  planetClasses: ReadonlyMap<string, PlanetClassView>,
): string | null {
  const views = [...planetClasses.values()];
  const narrows = (index: number, freed: ClassBody) =>
    views.some(
      (c) =>
        !opensTo(c, bodies[index]) &&
        opensTo(c, freed) &&
        bodies.every((b, i) => i === index || opensTo(c, b)),
    );
  const reasons = bodies.flatMap((body, i) => [
    ...(body.colonised && narrows(i, { ...body, colonised: false })
      ? [t("details.class.is_colonised", { name: body.name })]
      : []),
    ...(body.moon && narrows(i, { ...body, moon: false })
      ? [t("details.class.is_moon", { name: body.name })]
      : []),
  ]);
  return reasons.length === 0 ? null : t("details.class.fewer", { reasons: reasons.join(" ") });
}

/** What the core reads of a class to change a planet to or from it. */
export function classRule(view: PlanetClassView): PlanetClassRule {
  return { class: view.key, change: view.change, models: view.models };
}
