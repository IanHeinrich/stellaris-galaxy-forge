/** The empires of a save as the map colours them and the grid lays them out. */
import type { BlocView } from "../../generated/BlocView";
import type { PairView } from "../../generated/PairView";
import type { RelationsBand } from "../../generated/RelationsBand";
import type { Standings } from "../../generated/Standings";
import type { Tie } from "../../generated/Tie";
import type { OwnerColors } from "../visual/ownerColors";
import type { MessageKey } from "../i18n";
import type { OwnerEntry } from "./ownership";

/** The levels of relations from the best to the worst. */
export const BANDS: readonly RelationsBand[] = [
  "excellent",
  "positive",
  "neutral",
  "tense",
  "terrible",
];

/** What the map paints an empire whose relations are so. `.dip-band-*` has the outlines as well. */
export const BAND_COLORS: Record<RelationsBand, OwnerColors> = {
  excellent: { outline: 0x3f96e8, fill: 0x2f78bd },
  positive: { outline: 0x2a63b0, fill: 0x1c4480 },
  neutral: { outline: 0x717c90, fill: 0x474f5e },
  tense: { outline: 0xd98a34, fill: 0x8f5820 },
  terrible: { outline: 0xd6402f, fill: 0x8a251b },
};

/** The empire the others are judged by, white so it can't be taken for a level of relations. */
export const PICKED_COLORS: OwnerColors = { outline: 0xffffff, fill: 0x8d939c };
/** One it hasn't met, or the save says nothing of; and one in no bloc. */
export const PLAIN_COLORS: OwnerColors = { outline: 0x555a66, fill: 0x20232b };

/** A colour a bloc, in the order of their size; more blocs than that start over. */
const BLOC_COLORS: readonly OwnerColors[] = [
  { outline: 0x6fa8f0, fill: 0x1d4273 },
  { outline: 0x6cc7a8, fill: 0x17544a },
  { outline: 0xe0b04f, fill: 0x6b4a14 },
  { outline: 0xc58be6, fill: 0x54306e },
  { outline: 0xe98a7a, fill: 0x6e2f28 },
  { outline: 0x8ed0e0, fill: 0x245866 },
  { outline: 0xb9cf62, fill: 0x49561a },
  { outline: 0xe38fb9, fill: 0x6a2b4b },
];

/** Two empires by their ids in either order. */
const pairKey = (a: number, b: number) => (a < b ? `${a}:${b}` : `${b}:${a}`);

/** The `pairs` by their two empires, for `pairBetween`. */
export type Pairs = ReadonlyMap<string, PairView>;

export function pairsOf({ pairs }: Standings): Pairs {
  return new Map(pairs.map((pair) => [pairKey(pair.country, pair.other), pair]));
}

const TURNED: Record<Tie, Tie> = {
  overlord: "subject",
  subject: "overlord",
  fellow_subject: "fellow_subject",
  federation: "federation",
};

/** What is between the two, its tie as `country` sees it; null where they haven't met. */
export function pairBetween(pairs: Pairs, country: number, other: number): PairView | null {
  const pair = pairs.get(pairKey(country, other));
  if (pair === undefined) return null;
  if (pair.country === country) return pair;
  const tie = pair.tie === undefined ? {} : { tie: TURNED[pair.tie] };
  return { ...pair, country, other, ...tie };
}

/** A bloc as the map and the grid show it. */
export interface ShownBloc extends BlocView {
  colors: OwnerColors;
}

/** The blocs, the one of the most empires first, each with its colour. */
export function shownBlocs({ blocs }: Standings): ShownBloc[] {
  return [...blocs]
    .sort((a, b) => b.countries.length - a.countries.length)
    .map((bloc, at) => ({ ...bloc, colors: BLOC_COLORS[at % BLOC_COLORS.length] }));
}

/** The empires in no bloc, by id. */
export function empiresAlone({ empires, blocs }: Standings): number[] {
  const held = new Set(blocs.flatMap((bloc) => bloc.countries));
  return empires.map(({ country }) => country).filter((country) => !held.has(country));
}

export type Table = ReadonlyMap<number, OwnerEntry>;

function recoloured(table: Table, colorsOf: (country: number) => OwnerColors | undefined): Table {
  return new Map(
    [...table].map(([id, entry]) => [id, { ...entry, colors: colorsOf(id) ?? PLAIN_COLORS }]),
  );
}

/** The owners in the colour of their bloc. */
export function byBloc(table: Table, standings: Standings): Table {
  const colors = new Map(
    shownBlocs(standings).flatMap((bloc) => bloc.countries.map((id) => [id, bloc.colors])),
  );
  return recoloured(table, (id) => colors.get(id));
}

/** The owners in the colour of their relations with `country`. */
export function byOpinion(table: Table, standings: Standings, country: number): Table {
  const pairs = pairsOf(standings);
  return recoloured(table, (id) => {
    if (id === country) return PICKED_COLORS;
    const band = pairBetween(pairs, country, id)?.relations;
    return band && BAND_COLORS[band];
  });
}

/** The empires of the grid under their headings: each bloc, then those on their own. */
export interface GridGroup {
  /** The bloc; null for the empires in none. */
  bloc: ShownBloc | null;
  countries: readonly number[];
}

export function gridGroups(standings: Standings): GridGroup[] {
  const groups: GridGroup[] = shownBlocs(standings).map((bloc) => ({
    bloc,
    countries: headFirst(bloc),
  }));
  const alone = empiresAlone(standings);
  return alone.length === 0 ? groups : [...groups, { bloc: null, countries: alone }];
}

/** The countries of a bloc, its overlord before its subjects. */
function headFirst({ head, countries }: BlocView): readonly number[] {
  if (head.kind !== "overlord") return countries;
  return [head.id, ...countries.filter((id) => id !== head.id)];
}

/** The strongest thing between two empires, which is all a square of the grid has room for. */
export type GridTie = "war" | "overlord" | "subject" | "ally" | "truce" | "pact";

/**
 * All that ties the two, the strongest first. It is read from the row to the column: `overlord`
 * where the row's empire is the overlord.
 */
export function tiesOf({ at_war, tie, truce, pacts }: PairView): GridTie[] {
  const held: GridTie[] = [];
  if (at_war) held.push("war");
  if (tie === "overlord" || tie === "subject") held.push(TURNED_TIE[tie]);
  if (tie === "federation" || pacts.includes("alliance")) held.push("ally");
  if (truce !== undefined) held.push("truce");
  if (pacts.some((pact) => pact !== "embassy" && pact !== "alliance")) held.push("pact");
  return held;
}

export function strongestTie(pair: PairView): GridTie | null {
  return tiesOf(pair).at(0) ?? null;
}

/** A pair says what the other empire is, and a square what the row's empire is to it. */
const TURNED_TIE = { overlord: "subject", subject: "overlord" } as const;

interface TieLook {
  name: MessageKey;
  /** The game's icon for it, and what stands in for that until the game data is read. */
  icon: readonly string[];
  glyph: string;
}

export const GRID_TIES: Record<GridTie, TieLook> = {
  war: {
    name: "diplomacy.grid.tie.war",
    icon: ["sprite:GFX_diplomacy_status_war#1"],
    glyph: "⚔",
  },
  overlord: {
    name: "diplomacy.grid.tie.overlord",
    icon: ["sprite:GFX_diplomacy_status_has_vassal"],
    glyph: "▲",
  },
  subject: {
    name: "diplomacy.grid.tie.subject",
    icon: ["sprite:GFX_diplomacy_status_is_vassal"],
    glyph: "▽",
  },
  ally: {
    name: "diplomacy.grid.tie.ally",
    icon: ["sprite:GFX_diplomacy_status_federation"],
    glyph: "★",
  },
  truce: {
    name: "diplomacy.grid.tie.truce",
    icon: ["sprite:GFX_diplomacy_status_truce"],
    glyph: "⚑",
  },
  pact: {
    name: "diplomacy.grid.tie.pact",
    icon: ["sprite:GFX_diplomacy_status_defensive_pact"],
    glyph: "◆",
  },
};

export const TIES = Object.keys(GRID_TIES) as readonly GridTie[];
