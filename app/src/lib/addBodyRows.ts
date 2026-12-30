/** The rows of the window that adds a planet or a moon: a random one, then every class it can be. */
import type { BodyClassPick } from "../generated/BodyClassPick";
import type { PlanetClassView } from "../generated/PlanetClassView";
import { RANDOM_BODY_LABEL } from "./addBody";
import { RECENT_GROUP } from "./browsePicks";
import { t, type MessageKey } from "./i18n";
import { searchText } from "./text";

/** The row that leaves the class to the roll. */
export const RANDOM_ROW = "random";

/** What a class is listed under, in the order of the groups. */
const KINDS = ["habitable", "special", "uninhabitable", "asteroids"] as const;
type BodyKind = (typeof KINDS)[number];

const KIND_LABELS: Record<BodyKind, MessageKey> = {
  habitable: "edits.add_body.habitable",
  special: "edits.add_body.special",
  uninhabitable: "edits.add_body.uninhabitable",
  asteroids: "edits.add_body.asteroids",
};

/** The classes by key, as the loaded game data describes them. */
type Classes = ReadonlyMap<string, PlanetClassView>;

function kindOf(pick: BodyClassPick, classes: Classes): BodyKind {
  const view = classes.get(pick.key);
  if (view?.asteroid === true) return "asteroids";
  if (view?.habitable !== true) return "uninhabitable";
  return pick.special === true ? "special" : "habitable";
}

/** One group of the window's tree, with the classes it lists. */
export interface BodyGroup {
  id: string;
  label: string;
  picks: readonly BodyClassPick[];
}

/** The recent classes of `picks` and then each kind's, less a group with none. */
export function bodyGroups(
  picks: readonly BodyClassPick[],
  classes: Classes,
  recent: readonly string[],
): BodyGroup[] {
  const groups: BodyGroup[] = [
    { id: RECENT_GROUP.id, label: t(RECENT_GROUP.label), picks: recentPicks(picks, recent) },
    ...KINDS.map((kind) => ({
      id: kind,
      label: t(KIND_LABELS[kind]),
      picks: picks.filter((pick) => kindOf(pick, classes) === kind),
    })),
  ];
  return groups.filter((group) => group.picks.length > 0);
}

/** The classes of `picks` that `recent` names, in its order. */
export function recentPicks(
  picks: readonly BodyClassPick[],
  recent: readonly string[],
): BodyClassPick[] {
  return recent.flatMap((key) => picks.find((pick) => pick.key === key) ?? []);
}

/**
 * The rows `group` and `query` leave, the random one first where every group is listed, as they are
 * for a group that a moon's classes or a change of game data left empty.
 */
export function bodyRows(
  picks: readonly BodyClassPick[],
  groups: readonly BodyGroup[],
  group: string | null,
  query: string,
): string[] {
  const words = searchText(query.trim());
  const only = groups.find((g) => g.id === group)?.picks;
  const listed = only ?? picks;
  const found = listed.filter((pick) => searchText(pick.name).includes(words));
  const random = only === undefined && searchText(t(RANDOM_BODY_LABEL)).includes(words);
  return [...(random ? [RANDOM_ROW] : []), ...found.map((pick) => pick.key)];
}

/** Whether a class is habitable, in words. */
const habitableLine = ({ key }: BodyClassPick, classes: Classes) =>
  t(
    classes.get(key)?.habitable === true
      ? "edits.add_body.is_habitable"
      : "edits.add_body.not_habitable",
  );

/** What stands under a class's name: whether it is habitable, and the sizes it comes in. */
export function classLine(pick: BodyClassPick, classes: Classes) {
  const { min_size: min, max_size: max } = pick;
  const size =
    min === max
      ? t("edits.add_body.one_size", { size: String(min) })
      : t("edits.add_body.sizes", { min: String(min), max: String(max) });
  return `${habitableLine(pick, classes)} · ${size}`;
}

/** What is written of a body of `pick`'s class, with its size once it is rolled or chosen. */
export const bodyLine = (pick: BodyClassPick, size: number | null, classes: Classes) =>
  size === null
    ? habitableLine(pick, classes)
    : classLine({ ...pick, min_size: size, max_size: size }, classes);
