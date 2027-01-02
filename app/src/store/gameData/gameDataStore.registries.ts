/**
 * The registries read from the game's files: what each asks for, what it needs and what it gives.
 * A new one is a row in one of the two tables, and a field of the game data store under its name.
 */
import * as ipc from "../../api/ipc";
import type { StarClassPick } from "../../generated/StarClassPick";
import type { CapabilityFlag } from "../../lib/capabilities";
import { ready, WAITING, type Read } from "../../lib/read";
import type { GeneratorStarClass } from "./generatorStore";

/** A registry read whenever the game data loads or a file behind it changes. */
interface LoadedRow<A, V> {
  ask: () => Promise<A>;
  give: (answer: A) => V;
  /** What it holds before the game data loads. */
  empty: V;
}

/** A registry read the first time something shows it, then kept until the game data changes. */
interface FirstUseRow<A, V> {
  ask: () => Promise<A>;
  give: (answer: A) => V;
  /** The edit whose documents have a use for it; every document does where it is unset. */
  needs?: CapabilityFlag;
}

/** A registry held by the key `keyOf` reads off each entry. */
function byKey<E>(ask: () => Promise<E[]>, keyOf: (entry: E) => string) {
  return {
    ask,
    give: (entries: E[]): Map<string, E> => new Map(entries.map((e) => [keyOf(e), e])),
    empty: new Map<string, E>(),
  };
}

/** A registry held as the core answers it, `empty` until then. */
function asIs<V>(ask: () => Promise<V>, empty: V): LoadedRow<V, V> {
  return { ask, give: (answer) => answer, empty };
}

const key = (entry: { key: string }) => entry.key;
const name = (entry: { name: string }) => entry.name;

export const LOADED = {
  starClasses: byKey(ipc.getStarClasses, key),
  mapColors: byKey(ipc.getMapColors, name),
  /** The mod whose `flags/colors.txt` `mapColors` comes from; null for the game's own. */
  mapColorSource: asIs(ipc.getMapColorSource, null),
  /** Every emblem category and background a flag can use. */
  flagParts: asIs(ipc.getFlagParts, { emblems: [], backgrounds: [] }),
  planetClasses: byKey(ipc.getPlanetClasses, key),
  /** Every precursor definition, in definition order. */
  precursors: asIs(ipc.getPrecursors, []),
  /** The keys of the ages a pre-FTL civilisation goes through, first to last. */
  preFtlAges: asIs(ipc.getPreFtlAges, []),
  /** Modifier → what terraforming a planet that has it needs. */
  terraformCandidates: byKey(ipc.getTerraformCandidates, (c) => c.modifier),
  deposits: byKey(ipc.getDeposits, key),
  /** Bypass kind → its map icon frame, for the badge a bypass wears. */
  bypasses: byKey(ipc.getBypasses, key),
  starbaseLevels: byKey(ipc.getStarbaseLevels, key),
  /** Megastructure type key → its models, offset and how it is sized. */
  megastructureTypes: byKey(ipc.getMegastructureTypes, key),
  /** Ship size key → its `common/ship_sizes` icon, for the badge a fleet wears. */
  shipSizes: byKey(ipc.getShipSizes, key),
  countryTypes: byKey(ipc.getCountryTypes, name),
  /** Every resource an empire can store, in definition order. */
  strategicResources: asIs(ipc.getStrategicResources, []),
  relics: byKey(ipc.getRelicDefs, key),
  leaderClasses: byKey(ipc.getLeaderClasses, key),
  leaderTraits: byKey(ipc.getLeaderTraits, key),
  speciesTraits: byKey(ipc.getSpeciesTraits, key),
  /** Every leader tier, in definition order, whose first is a new leader's. */
  leaderTiers: asIs(ipc.getLeaderTiers, []),
  /** Council seat type → its name and icon. */
  councilPositions: byKey(ipc.getCouncilPositions, key),
  /** Every ethic, in definition order. */
  ethics: byKey(ipc.getEthics, key),
  authorities: byKey(ipc.getAuthorities, key),
  /** Every civic and origin, in definition order. */
  civics: byKey(ipc.getCivics, key),
  /** Every loaded mod file that could change the L-Cluster outcome. */
  lgateMods: asIs(ipc.getLgateOutcomeMods, []),
};

/** A registry held as the core answers it, read on first use. */
function whole<V>(ask: () => Promise<V>, needs?: CapabilityFlag): FirstUseRow<V, V> {
  return { ask, give: (answer) => answer, needs };
}

const FIRST_USE = {
  /** Every solar system initializer. */
  initializers: whole(ipc.getInitializers),
  /** Every galaxy shape a scenario can list itself under. */
  galaxyShapes: whole(ipc.getGalaxyShapes),
  /** Every model a planet's page offers. */
  planetModels: whole(ipc.getPlanetModels),
  /** Every landscape a body's page offers. */
  planetLandscapes: whole(ipc.getPlanetLandscapes),
  /** Every ambient object by key, with its portrait. */
  ambientObjects: byKey(ipc.getAmbientObjectTypes, key),
  /** The star classes a rolled system can have. */
  rolledStarClasses: {
    ask: ipc.getGeneratorStarClasses,
    give: (picks: StarClassPick[]): GeneratorStarClass[] =>
      picks.map(({ key, name, odds, random_odds }) => ({
        key,
        label: name,
        odds,
        randomOdds: random_odds,
      })),
  },
  /** The classes an added planet may take, by name. */
  addedPlanetClasses: whole(() => ipc.getBodyClasses(false)),
  /** The classes an added moon may take, by name. */
  addedMoonClasses: whole(() => ipc.getBodyClasses(true)),
  /** The arrangements a system of several stars is built in. */
  arrangements: whole(ipc.getStarArrangements, "added_systems"),
  /** Every star type a star slot offers, the usual ones first. */
  starTypes: whole(ipc.getStarTypes, "added_systems"),
  /** The modifiers a planet can be given, with the flags each sets. */
  modifierChoices: whole(ipc.getModifierChoices),
  /** The dig sites a planet can be given. */
  digSiteChoices: whole(ipc.getDigSiteChoices),
  /** Every technology, in the order an empire's standings follow. */
  technologies: whole(ipc.getTechnologies),
};

type Given<Row> = Row extends { give: (answer: never) => infer V } ? V : never;

export type FirstUse = keyof typeof FIRST_USE;

/** What the registry `N` holds once read. */
export type FirstUseValue<N extends FirstUse> = Given<(typeof FIRST_USE)[N]>;

/** The registries read with the game data, each under its name. */
export type LoadedRegistries = { [N in keyof typeof LOADED]: Given<(typeof LOADED)[N]> };

/** The registries read on first use, each under its name. */
export type FirstUseRegistries = { [N in FirstUse]: Read<FirstUseValue<N>> };

/** The edit a document must allow to have a use for the registry `row`; undefined for none. */
export function needsOf(row: FirstUse): CapabilityFlag | undefined {
  const { needs }: { needs?: CapabilityFlag } = FIRST_USE[row] as object;
  return needs;
}

function eachRow<T extends object, U>(table: T, make: (row: T[keyof T]) => U) {
  return Object.fromEntries(
    (Object.keys(table) as (keyof T)[]).map((row) => [row, make(table[row])]),
  );
}

export const NO_REGISTRIES = eachRow(LOADED, (row) => row.empty) as LoadedRegistries;

export const UNREAD = eachRow(FIRST_USE, () => WAITING) as FirstUseRegistries;

async function readRow<A, V>(row: LoadedRow<A, V> | FirstUseRow<A, V>): Promise<V> {
  return row.give(await row.ask());
}

/** Reads every registry of `LOADED` at once; rejects when one can't be read. */
export async function readLoaded(): Promise<LoadedRegistries> {
  const rows = Object.entries(LOADED) as [string, LoadedRow<unknown, unknown>][];
  const read = await Promise.all(rows.map(async ([row, of]) => [row, await readRow(of)] as const));
  return Object.fromEntries(read) as LoadedRegistries;
}

/** Whether `now` holds another reading of a registry of `LOADED` than `before`. */
export function loadedAnew(now: LoadedRegistries, before: LoadedRegistries): boolean {
  return (Object.keys(LOADED) as (keyof LoadedRegistries)[]).some(
    (row) => now[row] !== before[row],
  );
}

/** Reads the registry `row` of `FIRST_USE` as the field it lands in. */
export async function readFirstUse(row: FirstUse): Promise<Partial<FirstUseRegistries>> {
  const value = await readRow(FIRST_USE[row] as FirstUseRow<unknown, unknown>);
  return { [row]: ready(value) };
}
