/** What the "Add a system" window lists: its rows, their groups and what each one places. */
import type { MegastructureView } from "../generated/MegastructureView";
import type { PickSummary } from "../generated/PickSummary";
import type { Placing } from "../generated/Placing";
import type { SavedSystemPick } from "../generated/SavedSystemPick";
import type { StarClassView } from "../generated/StarClassView";
import type { StarCount } from "./multiStar";
import { pickedGroups } from "./browsePicks";
import { INTERNAL, isInternalStarClass } from "./details/starClass";
import { isOrdinaryStarBody, starCount } from "./details/starBody";
import { t, type MessageKey } from "./i18n";
import { isRuin } from "./megastructures/megastructureLabels";
import { specialKey, specialLabel, type SpecialEntry } from "./specialPicks";
import { searchText } from "./text";

/** One row of the window: a star, a random system of several stars, a special system, or one of My systems. */
export type AddEntry =
  | {
      kind: "star";
      view: StarClassView;
      name: string;
      /** What a system of it holds, once that is read. */
      summary: PickSummary | undefined;
      /** One of the stars the menu lists. */
      common: boolean;
      /** The class a crisis turns another one into. */
      crisis: boolean;
    }
  | { kind: "stars"; count: StarCount; name: string }
  | SpecialEntry
  | SavedEntry;

/** One of My systems, `name` being its name as the player reads it. */
export interface SavedEntry {
  kind: "saved";
  pick: SavedSystemPick;
  name: string;
}

/** What a row places: what the game generates, or the saved system `id`. */
export type RowPlacing = Placing | { kind: "saved"; id: string };

const SAVED = "saved:";
const STAR = "star:";
const STARS = "stars:";
const CLUSTER = "cluster:";

/** The key the window's pins, recents and highlight name a row by. */
export function entryKey(entry: AddEntry): string {
  switch (entry.kind) {
    case "star":
      return STAR + entry.view.key;
    case "stars":
      return STARS + entry.count;
    case "layout":
    case "cluster":
      return specialKey(entry);
    case "saved":
      return savedKey(entry.pick.id);
  }
}

/** The key of the saved system `id`'s row. */
export function savedKey(id: string): string {
  return SAVED + id;
}

/** What the row `key` places. */
export function placingOf(key: string): RowPlacing {
  if (key.startsWith(SAVED)) return { kind: "saved", id: key.slice(SAVED.length) };
  if (key.startsWith(CLUSTER)) return { kind: "cluster", cluster: key.slice(CLUSTER.length) };
  if (key.startsWith(STAR)) {
    return { kind: "system", pick: { kind: "class", star_class: key.slice(STAR.length) } };
  }
  if (key.startsWith(STARS)) {
    const count = Number(key.slice(STARS.length)) as StarCount;
    return { kind: "system", pick: { kind: "stars", count } };
  }
  return { kind: "system", pick: { kind: "layout", layout: key } };
}

export function entryName(entry: AddEntry): string {
  return entry.kind === "layout" || entry.kind === "cluster" ? specialLabel(entry) : entry.name;
}

/** What a search looks through: the row's name and key, its stars, named planets and what it comes with. */
export function searched(entry: AddEntry): string {
  const words = [entryName(entry), entryKey(entry)];
  if (entry.kind !== "star" && entry.kind !== "stars") {
    const { star_classes, named_bodies, notable_classes, comes_with } = entry.pick.summary;
    for (const list of [star_classes, named_bodies, notable_classes, comes_with ?? []]) {
      words.push(...list.map((found) => found.name));
    }
  }
  return searchText(words.join("\n"));
}

export const SAVED_GROUP = "saved";
export const COMMON_GROUP = "common";
export const STARS_GROUP = "stars";
export const SPECIAL_GROUP = "special";
const EXOTIC = "exotic";
const CRISIS = "crisis";
const SCRIPTS = "internal";
const UNIQUE = "unique";
const CLUSTERS = "clusters";
const RUINED = "ruined";
const OTHER = "other";
const COUNT = "stars:";
const MOD = "mod:";

const COUNT_LABELS: Readonly<Record<number, MessageKey>> = {
  1: "edits.add_groups.one_star",
  2: "edits.add_groups.two_stars",
  3: "edits.add_groups.three_stars",
  4: "edits.add_groups.four_stars",
};

/** The one group a star is filed in, besides the common stars and all of them. */
function starGroup(view: StarClassView, crisis: boolean): string {
  if (isInternalStarClass(view)) return SCRIPTS;
  if (crisis) return CRISIS;
  const count = starCount(view);
  if (count === 0) return EXOTIC;
  return count === 1 && !isOrdinaryStarBody(view.planet_keys[0]) ? EXOTIC : COUNT + count;
}

/** Whether `entry` comes with a megastructure that is a ruin. */
function comesRuined(entry: SpecialEntry, types: ReadonlyMap<string, MegastructureView>): boolean {
  return (entry.pick.summary.comes_with ?? []).some(({ kind, key }) => {
    const type = kind === "megastructure" ? types.get(key) : undefined;
    return type !== undefined && isRuin(type);
  });
}

/**
 * Every group that holds `entry`, less the pinned and recent ones. The classes a mod keeps for its
 * scripts, unnamed and by the hundred, stand in theirs alone, so All leaves them out.
 */
function groupsOf(entry: AddEntry, types: ReadonlyMap<string, MegastructureView>): string[] {
  switch (entry.kind) {
    case "saved":
      return [SAVED_GROUP];
    case "star": {
      const own = starGroup(entry.view, entry.crisis);
      if (own === SCRIPTS) return [own];
      return entry.common ? [COMMON_GROUP, STARS_GROUP, own] : [STARS_GROUP, own];
    }
    case "stars":
      return [STARS_GROUP, COUNT + entry.count];
    case "cluster":
      return [SPECIAL_GROUP, CLUSTERS, ...(comesRuined(entry, types) ? [RUINED] : [])];
    case "layout": {
      const { unique, group } = entry.pick.layout;
      const own = [
        ...(group === null && unique ? [UNIQUE] : []),
        ...(comesRuined(entry, types) ? [RUINED] : []),
        ...(group === null ? [] : [MOD + group]),
      ];
      return [SPECIAL_GROUP, ...(own.length > 0 ? own : [OTHER])];
    }
  }
}

/** One group of the window's tree. */
export interface AddGroup {
  id: string;
  label: string;
  entries: AddEntry[];
  /** It is a part of the stars or of the special systems. */
  part?: true;
  /** It is My systems, or starts the stars or the special systems. */
  apart?: true;
}

function groupLabel(id: string): string {
  if (id.startsWith(MOD)) return id.slice(MOD.length);
  if (id.startsWith(COUNT)) {
    const count = Number(id.slice(COUNT.length));
    const label = COUNT_LABELS[count];
    return label === undefined ? t("details.star.group_count", { n: count }) : t(label);
  }
  return t(LABELS[id]);
}

const LABELS: Readonly<Record<string, MessageKey>> = {
  [SAVED_GROUP]: "edits.add_groups.saved",
  [COMMON_GROUP]: "edits.add_groups.common",
  [STARS_GROUP]: "edits.add_groups.stars",
  [EXOTIC]: "edits.add_groups.exotic",
  [CRISIS]: "details.star.group_crisis",
  [SCRIPTS]: INTERNAL,
  [SPECIAL_GROUP]: "edits.add_groups.special",
  [UNIQUE]: "edits.special_picks.unique",
  [CLUSTERS]: "edits.special_picks.clusters",
  [RUINED]: "edits.special_picks.ruined",
  [OTHER]: "edits.special_picks.other",
};

function byName(a: AddEntry, b: AddEntry): number {
  return entryName(a).localeCompare(entryName(b));
}

/**
 * The groups the window's tree lists: the pinned and recent rows, My systems, then the stars by how
 * many a system has and the special systems by what they are, each left out when empty. My systems
 * stands even then where the document takes them, as `takesSaved` says. The special systems no
 * galaxy places have a group for each mod that defines them.
 */
export function addGroups(
  entries: readonly AddEntry[],
  pinned: readonly string[],
  recent: readonly string[],
  types: ReadonlyMap<string, MegastructureView>,
  takesSaved = false,
): AddGroup[] {
  const held = new Map<string, AddEntry[]>(takesSaved ? [[SAVED_GROUP, []]] : []);
  // A random system leads the stars of its count; the rest stand by name.
  const sorted = [...entries].sort(
    (a, b) => Number(b.kind === "stars") - Number(a.kind === "stars") || byName(a, b),
  );
  for (const entry of sorted) {
    for (const id of groupsOf(entry, types)) held.set(id, [...(held.get(id) ?? []), entry]);
  }
  const parts = (prefix: string, order: (a: string, b: string) => number) =>
    [...held.keys()].filter((id) => id.startsWith(prefix)).sort(order);
  const counts = parts(
    COUNT,
    (a, b) => Number(a.slice(COUNT.length)) - Number(b.slice(COUNT.length)),
  );
  const mods = parts(MOD, (a, b) => a.localeCompare(b));
  const starParts = [...counts, EXOTIC, CRISIS, SCRIPTS];
  const specialParts = [UNIQUE, CLUSTERS, RUINED, OTHER, ...mods];

  // All the stars go by count, and by name within one, as their parts under them do.
  if (held.has(STARS_GROUP)) {
    const inOrder = starParts.flatMap((id) => (id === SCRIPTS ? [] : (held.get(id) ?? [])));
    held.set(STARS_GROUP, inOrder);
  }

  const own = [
    SAVED_GROUP,
    COMMON_GROUP,
    STARS_GROUP,
    ...starParts,
    SPECIAL_GROUP,
    ...specialParts,
  ];
  const isPart = new Set([...starParts, ...specialParts]);
  const starts = new Set([
    SAVED_GROUP,
    held.has(COMMON_GROUP) ? COMMON_GROUP : STARS_GROUP,
    SPECIAL_GROUP,
  ]);
  return [
    ...pickedGroups(entries, entryKey, pinned, recent),
    ...own.flatMap((id): AddGroup[] => {
      const rows = held.get(id);
      if (rows === undefined) return [];
      const place = isPart.has(id)
        ? { part: true as const }
        : starts.has(id)
          ? { apart: true as const }
          : {};
      return [{ id, label: groupLabel(id), entries: rows, ...place }];
    }),
  ];
}

/** Every row All lists: My systems, the stars, then the special systems. */
export function allEntries(groups: readonly AddGroup[]): AddEntry[] {
  return [SAVED_GROUP, STARS_GROUP, SPECIAL_GROUP].flatMap(
    (id) => groups.find((group) => group.id === id)?.entries ?? [],
  );
}

/**
 * The rows of the group `picked`, or every row for one the tree doesn't list, whose words
 * hold `query`.
 */
export function visibleEntries(
  groups: readonly AddGroup[],
  picked: string | null,
  query: string,
): AddEntry[] {
  const rows = groups.find((group) => group.id === picked)?.entries ?? allEntries(groups);
  const words = searchText(query.trim());
  return words === "" ? rows : rows.filter((entry) => searched(entry).includes(words));
}
