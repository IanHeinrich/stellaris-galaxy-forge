/**
 * The models a save planet or star can take, those the game uses on its class first, and how its
 * page and the window that changes its look name them.
 */
import type { PlanetClassView } from "../../generated/PlanetClassView";
import type { PlanetModelChoice } from "../../generated/PlanetModelChoice";
import { t, type MessageKey } from "../i18n";
import type { Find } from "../read";
import { numberedWords } from "../text";
import type { GroupedRow } from "./picker";

/** The row that takes the planet's own model off, back to its class's. */
export const DEFAULT_MODEL = "";
export const DEFAULT_MODEL_LABEL: MessageKey = "details.model.default";

/** The hover text of the button that opens the window. */
export const MODEL_TITLE: MessageKey = "details.model.title";
export const STAR_MODEL_TITLE: MessageKey = "details.model.star_title";

/** What stands in the list's place while no game data lists the models. */
export const MODELS_NEED_GAME_DATA: MessageKey = "details.model.needs_game_data";

/** `avian_01_habitat_phase_03_entity` as `Avian 1 Habitat Phase 3`, as the game data names others. */
function modelWords(entity: string): string {
  return numberedWords(entity.replace(/_entity$/, ""));
}

/** The label of `current`: its model's, its key's words where no model matches, or `none` for null. */
export function modelLabel(
  find: Find<PlanetModelChoice> | null,
  current: string | null,
  none: MessageKey = DEFAULT_MODEL_LABEL,
): string {
  if (current === null) return t(none);
  return find?.((m) => m.entity === current)?.label ?? modelWords(current);
}

/**
 * Whether a body of the class `view`, a `star` or not, takes a star's models: every star but a brown
 * dwarf, one of a class the install lacks among them.
 */
export function takesStarModels(star: boolean, view: PlanetClassView | undefined): boolean {
  return star && view?.draws_as_planet !== true;
}

/**
 * Those of `models` a body of the class `view` shows: a star's where `ofStar`, less its class's own,
 * which Default stands for, else a planet's.
 */
export function modelsFor(
  models: readonly PlanetModelChoice[],
  view: PlanetClassView | undefined,
  ofStar: boolean,
): PlanetModelChoice[] {
  return models.filter(
    (model) => (model.star === true) === ofStar && !(ofStar && model.entity === view?.star_model),
  );
}

/** The star class of planet `model` is the own model of; undefined for one of no class. */
export function classOfStarModel(
  model: string,
  classes: ReadonlyMap<string, PlanetClassView>,
): PlanetClassView | undefined {
  return [...classes.values()].find((view) => view.star_model === model);
}

/**
 * `none`, then the models the game uses on `planetClass` under "Usual for" the class's name, then
 * every other. A model the planet has that `models` lacks is listed with the usual ones, by its key's words.
 */
export function modelRows(
  models: readonly PlanetModelChoice[],
  planetClass: string,
  className: string,
  current: string | null,
  none: MessageKey = DEFAULT_MODEL_LABEL,
): GroupedRow[] {
  const usualGroup = t("details.model.usual_group", { className });
  const usual: GroupedRow[] = [];
  const other: GroupedRow[] = [];
  for (const model of models) {
    const row = { key: model.entity, label: model.label };
    if (model.classes.includes(planetClass)) usual.push({ ...row, group: usualGroup });
    else other.push({ ...row, group: t("details.model.other_group") });
  }
  if (current !== null && !models.some((m) => m.entity === current)) {
    usual.unshift({ key: current, label: modelWords(current), group: usualGroup });
  }
  return [{ key: DEFAULT_MODEL, label: t(none) }, ...usual, ...other];
}
