/**
 * An empire's stored resources: the rows its page shows, the op a change sends, and the rows of the
 * picker that adds a resource.
 */
import type { Op } from "../../generated/Op";
import type { ResourceAmount } from "../../generated/ResourceAmount";
import type { ResourceAmountView } from "../../generated/ResourceAmountView";
import type { StrategicResourceView } from "../../generated/StrategicResourceView";
import { byLabel, searchText, type PickerSection, type PickRow } from "../details/picker";
import { resourceLabel } from "../details/resources";
import { t } from "../i18n";
import { compareResources } from "../resources";
import { AREA_RESOURCES } from "../technologies/technologies";

/** The resources every empire's page shows, held or not, where the install defines them. */
const ALWAYS_SHOWN = [
  "energy",
  "minerals",
  "food",
  "consumer_goods",
  "alloys",
  "influence",
  "unity",
  "trade",
];

/** Resources the technologies window shows, by the points saved up in each area. */
const IN_RESEARCH: readonly string[] = Object.values(AREA_RESOURCES);

/** A resource with how much of it an empire has. */
export interface StoredRow extends ResourceAmountView {
  /** How much an empire can store before what raises it; `null` for no limit, or one not known. */
  max: number | null;
  /**
   * The mod that adds it; `null` for the base game, and for every row without game data.
   * `undefined` where the game data doesn't define it.
   */
  source: string | null | undefined;
}

/**
 * The rows for what an empire holds: the resources every page shows, any other it has, and those
 * the player `picked` to add. One the install does not define keeps its key's words as its name.
 */
export function storedRows(
  held: readonly ResourceAmount[],
  defs: readonly StrategicResourceView[],
  picked: readonly string[],
): StoredRow[] {
  const defined = new Map(defs.map((def) => [def.key, def]));
  const keys = new Set([
    ...ALWAYS_SHOWN.filter((key) => defined.has(key)),
    ...held.map((each) => each.resource),
    ...picked,
  ]);
  const listed = [...keys].filter((key) => !IN_RESEARCH.includes(key));
  return listed.sort(compareResources).map((resource) => {
    const def = defined.get(resource);
    return {
      resource,
      amount: held.find((each) => each.resource === resource)?.amount ?? 0,
      name: def?.name ?? resourceLabel(resource),
      icon: def?.icon ?? null,
      max: def?.max ?? null,
      source: def === undefined && defs.length > 0 ? undefined : (def?.source ?? null),
    };
  });
}

/** A section for each mod among `rows`, by name. */
function modSections<R extends { source: string | null | undefined }>(
  rows: readonly R[],
): PickerSection<R>[] {
  const mods = new Set(rows.flatMap((row) => row.source ?? []));
  return [...mods]
    .sort((a, b) => a.localeCompare(b))
    .map((mod) => ({ title: mod, rows: rows.filter((row) => row.source === mod) }));
}

/** Whether a row folds away with the resources mods add. */
export function fromMod(row: StoredRow): boolean {
  return row.source !== null;
}

/** Whether it is one of the resources every empire's page shows. */
export function isMain(row: StoredRow): boolean {
  return ALWAYS_SHOWN.includes(row.resource);
}

/** Whether an empire has more of it stored than it can keep without what raises the limit. */
export function isOverLimit(row: StoredRow): boolean {
  return row.max !== null && row.amount > row.max;
}

export function matchesStored(row: StoredRow, query: string): boolean {
  const search = searchText([row.name, row.resource, row.source ?? ""]);
  return search.includes(searchText(query.trim()));
}

/**
 * The rows that stay in view, how many are from mods, and a section for each mod over those
 * `query` leaves, the ones the game data doesn't define last.
 */
export function storedSections(rows: readonly StoredRow[], query: string) {
  const folded = rows.filter(fromMod);
  const matching = folded.filter((row) => matchesStored(row, query));
  const unknown = {
    title: t("entity.stored.unknown"),
    rows: matching.filter((row) => row.source === undefined),
  };
  return {
    base: rows.filter((row) => !fromMod(row)),
    fromMods: folded.length,
    mods: [...modSections(matching), ...(unknown.rows.length > 0 ? [unknown] : [])],
  };
}

/** The op that gives country `country` `amount` of `resource`, its line placed as `defs` orders it. */
export function setStoredResourceOp(
  country: number,
  resource: string,
  amount: number,
  defs: readonly StrategicResourceView[],
): Op {
  const keys = defs.map((def) => def.key);
  const at = keys.indexOf(resource);
  const after = at === -1 ? keys : keys.slice(0, at);
  return { type: "SetStoredResource", country, resource, amount, after };
}

/** One resource the picker offers. */
export interface ResourcePickRow extends PickRow, ResourceAmountView {
  /** The mod that adds it; `null` for the base game. */
  source: string | null;
}

/** The picker's rows, by name: every resource the page does not show yet, research apart. */
export function resourcePickRows(
  defs: readonly StrategicResourceView[],
  shown: readonly string[],
): ResourcePickRow[] {
  const rows = defs
    .filter((def) => !shown.includes(def.key) && !IN_RESEARCH.includes(def.key))
    .map((def): ResourcePickRow => ({
      resource: def.key,
      amount: 0,
      name: def.name,
      icon: def.icon,
      source: def.source,
      label: def.name,
      usual: def.source === null,
      search: searchText([def.name, def.key]),
    }));
  return byLabel(rows);
}

/** The rows `query` leaves: the base game's, then each mod's under its name. */
export function resourcePickSections(
  rows: readonly ResourcePickRow[],
  query: string,
): PickerSection<ResourcePickRow>[] {
  const words = searchText(query.trim());
  const matching = rows.filter((row) => row.search.includes(words));
  const base = {
    title: t("entity.resource_picker.base_game"),
    rows: matching.filter((row) => row.source === null),
  };
  return [base, ...modSections(matching)].filter((section) => section.rows.length > 0);
}
