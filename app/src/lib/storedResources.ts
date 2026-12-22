/**
 * An empire's stored resources: the rows its page shows, the op a change sends, and the rows of the
 * picker that adds a resource.
 */
import type { Op } from "../generated/Op";
import type { ResourceAmount } from "../generated/ResourceAmount";
import type { ResourceAmountView } from "../generated/ResourceAmountView";
import type { StrategicResourceView } from "../generated/StrategicResourceView";
import { byLabel, searchText, type PickerSection, type PickRow } from "./details/picker";
import { resourceLabel } from "./details/resources";
import { t } from "./i18n";
import { compareResources } from "./resources";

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

/** A row of the Stored resources block. */
export interface StoredRow extends ResourceAmountView {
  /** How much an empire can store before what raises it; `null` for no limit, or one not known. */
  max: number | null;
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
  return [...keys].sort(compareResources).map((resource) => {
    const def = defined.get(resource);
    return {
      resource,
      amount: held.find((each) => each.resource === resource)?.amount ?? 0,
      name: def?.name ?? resourceLabel(resource),
      icon: def?.icon ?? null,
      max: def?.max ?? null,
    };
  });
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
  /** The mod that defines it; `null` for the base game. */
  source: string | null;
}

/** The picker's rows, by name: every resource the page does not show yet. */
export function resourcePickRows(
  defs: readonly StrategicResourceView[],
  shown: readonly string[],
): ResourcePickRow[] {
  const rows = defs
    .filter((def) => !shown.includes(def.key))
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
  const words = query.trim().toLowerCase();
  const matching = rows.filter((row) => row.search.includes(words));
  const mods = new Set(matching.map((row) => row.source).filter((source) => source !== null));
  return [null, ...[...mods].sort((a, b) => a.localeCompare(b))]
    .map((source) => ({
      title: source ?? t("entity.resource_picker.base_game"),
      rows: matching.filter((row) => row.source === source),
    }))
    .filter((section) => section.rows.length > 0);
}
