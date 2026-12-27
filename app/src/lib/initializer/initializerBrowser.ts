import type { DepositView } from "../../generated/DepositView";
import type { InitPlanetView } from "../../generated/InitPlanetView";
import type { InitializerView } from "../../generated/InitializerView";
import type { SystemNode } from "../../generated/SystemNode";
import { pickedGroups } from "../browsePicks";
import { t, type MessageKey } from "../i18n";
import { groupInitializers, type ModRef } from "./initializerGroups";
import { compareResources } from "../resources";

/** The choice that leaves the system to the game, which is no initializer at all. */
export const RANDOM_KEY = "@random";

export interface BrowserEntry {
  entry: InitializerView;
  /** Systems in the open document that already use this initializer. */
  uses: number;
}

export interface BrowserGroup {
  id: string;
  label: string;
  entries: BrowserEntry[];
}

function uses(entry: InitializerView, counts: ReadonlyMap<string, number>): BrowserEntry {
  return { entry, uses: counts.get(entry.name) ?? 0 };
}

/**
 * What the initializer browser lists: your pinned and recent picks first, then every group the
 * game data defines, each entry carrying how many systems already use it.
 */
export function browserGroups(
  list: InitializerView[],
  mods: ModRef[],
  pinned: readonly string[],
  recent: readonly string[],
  counts: ReadonlyMap<string, number>,
): BrowserGroup[] {
  return [
    ...pickedGroups(list, (entry) => entry.name, pinned, recent),
    ...groupInitializers(list, mods),
  ].map((group) => ({
    id: group.id,
    label: group.label,
    entries: group.entries.map((entry) => uses(entry, counts)),
  }));
}

function addDeposits(
  totals: Map<string, number>,
  body: InitPlanetView,
  deposits: ReadonlyMap<string, DepositView>,
): void {
  for (const key of body.deposits) {
    for (const [resource, amount] of deposits.get(key)?.produces ?? []) {
      totals.set(resource, (totals.get(resource) ?? 0) + amount);
    }
  }
  for (const moon of body.moons) addDeposits(totals, moon, deposits);
}

/**
 * What the whole system the initializer spawns produces: every body's and moon's deposits summed
 * per resource, in the game's display order.
 */
export function initializerTotals(
  entry: InitializerView,
  deposits: ReadonlyMap<string, DepositView>,
): Array<[string, number]> {
  const totals = new Map<string, number>();
  for (const body of entry.planets) addDeposits(totals, body, deposits);
  return [...totals].sort((a, b) => compareResources(a[0], b[0]));
}

/** What the menu calls a new system with no initializer, and the line under it: the game picks one. */
const RANDOM_SYSTEM: MessageKey = "overlays.menu.random";
const PICKED_AT_START: MessageKey = "overlays.menu.random_at_start";

export interface NewSystemRow {
  label: string;
  /** The initializer the row spawns the system from, `null` for random. */
  key: string | null;
  /** The key, shown on the right, or for random what that means, shown under it. */
  detail: string;
}

/**
 * The rows that create a system without asking: this machine's default, and the last initializer
 * used where that is something else.
 */
export function newSystemRows(defaultKey: string | null, lastUsed: string | null): NewSystemRow[] {
  const rows: NewSystemRow[] = [
    defaultKey === null
      ? { label: t(RANDOM_SYSTEM), key: null, detail: t(PICKED_AT_START) }
      : { label: t("edits.initializers.new_system"), key: defaultKey, detail: defaultKey },
  ];
  if (lastUsed !== null && lastUsed !== defaultKey) {
    rows.push({ label: t("edits.initializers.new_system_last"), key: lastUsed, detail: lastUsed });
  }
  return rows;
}

/** The keys the targets already carry, the random key standing in for no initializer at all. */
export function currentKeys(
  targets: readonly number[],
  systems: ReadonlyMap<number, SystemNode>,
): Set<string> {
  const keys = new Set<string>();
  for (const id of targets) {
    const system = systems.get(id);
    if (system !== undefined) keys.add(system.initializer === "" ? RANDOM_KEY : system.initializer);
  }
  return keys;
}
