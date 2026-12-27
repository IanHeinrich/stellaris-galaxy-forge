import type { DepositView } from "../../generated/DepositView";
import type { InitPlanetView } from "../../generated/InitPlanetView";
import type { InitializerView } from "../../generated/InitializerView";
import type { SystemNode } from "../../generated/SystemNode";
import type { MegastructureView } from "../../generated/MegastructureView";
import type { Placing } from "../../generated/Placing";
import {
  addGroups,
  entryKey,
  placingOf,
  SPECIAL_GROUP,
  type AddEntry,
  type RowPlacing,
} from "../addSystemRows";
import { pickedGroups } from "../browsePicks";
import { messageText, t, type MessageKey } from "../i18n";
import { compareResources } from "../resources";
import { specialKey, specialLabel, type SpecialEntry } from "../specialPicks";
import { categoryOf, fileStem, stemLabel } from "./initializerGroups";

/** The choice that leaves the system to the game, which is no initializer at all. */
export const RANDOM_KEY = "@random";

/** The placing of a random pick, which the game makes when it starts the galaxy. */
const RANDOM_PLACING: Placing = { kind: "system", pick: { kind: "random" } };

type LayoutEntry = Extract<SpecialEntry, { kind: "layout" }>;
type ClusterEntry = Extract<SpecialEntry, { kind: "cluster" }>;

/** One row of the window besides Random: an initializer, or a cluster of several placed together. */
export type BrowserEntry =
  | {
      kind: "initializer";
      view: InitializerView;
      /** What the special systems say of it; null for one that isn't special. */
      special: LayoutEntry | null;
    }
  | { kind: "cluster"; special: ClusterEntry };

/** The key the window's pins, recents and highlight name a row by. */
export function browserKey(entry: BrowserEntry): string {
  return entry.kind === "initializer" ? entry.view.name : entryKey(entry.special);
}

/** What the row `key` shows and places. */
export function browserPlacing(key: string): RowPlacing {
  return key === RANDOM_KEY ? RANDOM_PLACING : placingOf(key);
}

/**
 * Whether another roll of a row of either window can look different; a random system's, the null
 * row, always can.
 */
export function entryVaries(entry: BrowserEntry | AddEntry | null): boolean {
  if (entry?.kind === "initializer") return entry.view.varies;
  return entry?.kind !== "layout" || entry.pick.varies;
}

/** Whether a row has Shuffle: where another roll can differ, or the last one `failed`. */
export function offersShuffle(entry: BrowserEntry | AddEntry | null, failed: string | null) {
  return failed !== null || entryVaries(entry);
}

/** The row's name, as a player would know the system. */
export function browserLabel(entry: BrowserEntry): string {
  return entry.kind === "initializer" ? messageText(entry.view.label) : specialLabel(entry.special);
}

/**
 * The window's rows by name: every initializer of the game data and, where a new system is
 * placed, the clusters among `special`.
 */
export function browserEntries(
  list: readonly InitializerView[],
  special: readonly SpecialEntry[],
  clusters: boolean,
): BrowserEntry[] {
  const layouts = new Map(
    special.flatMap((entry) => (entry.kind === "layout" ? [[specialKey(entry), entry]] : [])),
  );
  const rows: BrowserEntry[] = list.map((view) => ({
    kind: "initializer",
    view,
    special: layouts.get(view.name) ?? null,
  }));
  for (const entry of special) {
    if (clusters && entry.kind === "cluster") rows.push({ kind: "cluster", special: entry });
  }
  const named = rows.map((entry) => ({ entry, name: browserLabel(entry) }));
  return named.sort((a, b) => a.name.localeCompare(b.name)).map(({ entry }) => entry);
}

export interface BrowserGroup {
  id: string;
  label: string;
  entries: BrowserEntry[];
  /** It is a part of the special systems, of the mods or of the other systems. */
  part?: true;
  /** It starts a run of groups. */
  apart?: true;
}

const GUARDIANS = "guardian";
const MODS = "mods";
const SPECIAL_MODS = "special_mods";
const OTHERS = "others";
const MOD = "mod:";
const FILE = "file:";

/** The kinds of system the tree lists, each with the categories it holds and the files besides. */
const KINDS: readonly { id: string; label: MessageKey; holds: readonly string[] }[] = [
  { id: "empire", label: "edits.initializers.kind_empire", holds: ["empire"] },
  { id: "origin", label: "edits.initializers.kind_origin", holds: ["origin"] },
  { id: "fallen_empire", label: "edits.initializers.kind_fallen", holds: ["fallen_empire"] },
  { id: "marauder", label: "edits.initializers.kind_marauder", holds: ["marauder"] },
  {
    id: GUARDIANS,
    label: "edits.initializers.kind_guardian",
    holds: ["leviathan", "hostile", "crisis"],
  },
];

function kindOf(view: InitializerView): string | null {
  const category = fileStem(view.source).startsWith("crisis_") ? "crisis" : categoryOf(view);
  return KINDS.find((kind) => category !== null && kind.holds.includes(category))?.id ?? null;
}

/** The parts of a group, by name, from the rows each holds by its label. */
function partsOf(prefix: string, held: ReadonlyMap<string, BrowserEntry[]>): BrowserGroup[] {
  return [...held]
    .sort(([a], [b]) => a.localeCompare(b))
    .map(([label, entries]) => ({ id: prefix + label, label, entries, part: true }));
}

function hold(held: Map<string, BrowserEntry[]>, id: string, entry: BrowserEntry): void {
  const rows = held.get(id);
  if (rows === undefined) held.set(id, [entry]);
  else rows.push(entry);
}

/**
 * The groups the window's tree lists, each left out when empty: the pinned and recent rows, the
 * kinds of system, the special systems as the "Add a system" window parts them, the systems of
 * each mod, and the game's own that none of those holds, by file.
 */
export function browserGroups(
  entries: readonly BrowserEntry[],
  pinned: readonly string[],
  recent: readonly string[],
  types: ReadonlyMap<string, MegastructureView>,
): BrowserGroup[] {
  const kinds = new Map<string, BrowserEntry[]>();
  const mods = new Map<string, BrowserEntry[]>();
  const files = new Map<string, BrowserEntry[]>();
  for (const entry of entries) {
    if (entry.kind === "cluster") continue;
    const { view, special } = entry;
    const kind = kindOf(view);
    if (kind !== null) hold(kinds, kind, entry);
    if (view.mod_name !== null) hold(mods, view.mod_name, entry);
    else if (kind === null && special === null) {
      hold(files, stemLabel(fileStem(view.source)), entry);
    }
  }
  const byKey = new Map(entries.map((entry) => [browserKey(entry), entry]));
  const all = addGroups(
    entries.flatMap((entry) => entry.special ?? []),
    [],
    [],
    types,
  ).map((group) => ({
    ...group,
    entries: group.entries.flatMap((entry) => byKey.get(entryKey(entry)) ?? []),
  }));
  // Each mod has a group further down, so its special systems share one part here.
  const special: BrowserGroup[] = all.filter((group) => !group.id.startsWith(MOD));
  const parted = new Set(special.flatMap((group) => (group.part ? group.entries : [])));
  const rest = (special.find((group) => group.id === SPECIAL_GROUP)?.entries ?? []).filter(
    (entry) => !parted.has(entry),
  );
  if (rest.length > 0) {
    const label = t("edits.initializers.from_mods");
    special.push({ id: SPECIAL_MODS, label, entries: rest, part: true });
  }
  const whole = (id: string, label: MessageKey, parts: BrowserGroup[]): BrowserGroup[] => {
    if (parts.length === 0) return [];
    const held = new Set(parts.flatMap((part) => part.entries));
    const rows = entries.filter((entry) => held.has(entry));
    return [{ id, label: t(label), entries: rows, apart: true }, ...parts];
  };
  const own = KINDS.flatMap(({ id, label }): BrowserGroup[] => {
    const rows = kinds.get(id);
    return rows === undefined ? [] : [{ id, label: t(label), entries: rows }];
  });
  if (own.length > 0) own[0].apart = true;
  return [
    ...pickedGroups(entries, browserKey, pinned, recent),
    ...own,
    ...special,
    ...whole(MODS, "edits.initializers.from_mods", partsOf(MOD, mods)),
    ...whole(OTHERS, "edits.initializers.other_systems", partsOf(FILE, files)),
  ];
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
