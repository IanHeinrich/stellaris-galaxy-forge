import { create } from "zustand";
import type { Standings } from "../../generated/Standings";
import { TIE_KINDS, type GraphShown } from "../../lib/empires/orbits";
import { BANDS, byBloc, byOpinion, type Table } from "../../lib/empires/standings";
import { lastOf } from "../../lib/memo";
import { useMapChromeStore } from "../mapChromeStore";
import { lastAnswer, usePageStore } from "../pages/pageStore";

/** What the map colours the empires by while it shows diplomacy. */
export type ColourBy = "blocs" | "opinion";

/** How the window of opinions shows them: one empire amid the others, all of them, or a table. */
export type GraphOf = "one" | "all";
export type OpinionsAs = GraphOf | "table";

/** What a graph is to show or hide. */
export interface GraphChange {
  bands?: Partial<GraphShown["bands"]>;
  ties?: Partial<GraphShown["ties"]>;
  fallen?: boolean;
}

/** The map of a save's diplomacy, and the window of its empires' opinions. */
export interface DiplomacyMapState {
  /** What the territories are coloured by; null while they have their own colours. */
  shown: ColourBy | null;
  /** The empire whose relations the colours tell; null before one is picked. */
  country: number | null;
  /** Whether the window of opinions is open over the map. */
  grid: boolean;
  view: OpinionsAs;
  /** What each graph shows. */
  graphs: Readonly<Record<GraphOf, GraphShown>>;
  /** Colours the map, by the relations of `country` where one is given and by bloc otherwise. */
  show(country?: number): void;
  colourBy(by: ColourBy): void;
  pick(country: number): void;
  hide(): void;
  openGrid(): void;
  closeGrid(): void;
  showView(view: OpinionsAs): void;
  /** Shows or hides some of what the graph `of` shows, all else staying as it is. */
  showInGraph(of: GraphOf, change: GraphChange): void;
  reset(): void;
}

/** Each of `keys` as on, or off. */
export function each<K extends string>(keys: readonly K[], on: boolean): Record<K, boolean> {
  return Object.fromEntries(keys.map((key) => [key, on])) as Record<K, boolean>;
}

const EVERYTHING: GraphShown = {
  bands: each(BANDS, true),
  ties: each(TIE_KINDS, true),
  fallen: true,
};

/** So many lines cross between all empires that the commonest start hidden. */
const CLEARER: GraphShown = {
  ...EVERYTHING,
  bands: { ...EVERYTHING.bands, neutral: false },
  ties: { ...EVERYTHING.ties, truce: false },
};

const CLOSED = { shown: null, country: null, grid: false } as const;

/** The empire to judge the others by: the one picked, else the player's, else the first. */
export function middleOf(
  { empires }: Standings,
  ...wanted: readonly (number | null | undefined)[]
): number | undefined {
  const held = new Set(empires.map(({ country }) => country));
  return wanted.find((each) => each != null && held.has(each)) ?? empires.at(0)?.country;
}

export const useDiplomacyMapStore = create<DiplomacyMapState>((set) => ({
  ...CLOSED,
  view: "one",
  graphs: { one: EVERYTHING, all: CLEARER },
  show(country) {
    // The colours are those of the territories, so they have to be drawn.
    useMapChromeStore.getState().setLayerQuietly("owners", true);
    set(country === undefined ? { shown: "blocs" } : { shown: "opinion", country });
  },
  colourBy: (shown) => set({ shown }),
  pick: (country) => set({ country }),
  hide: () => set({ shown: null }),
  openGrid: () => set({ grid: true }),
  closeGrid: () => set({ grid: false }),
  showView: (view) => set({ view }),
  showInGraph: (of, { bands, ties, fallen }) =>
    set(({ graphs }) => {
      const was = graphs[of];
      const now: GraphShown = {
        bands: { ...was.bands, ...bands },
        ties: { ...was.ties, ...ties },
        fallen: fallen ?? was.fallen,
      };
      return { graphs: { ...graphs, [of]: now } };
    }),
  reset: () => set(CLOSED),
}));

const coloured = lastOf<Table>();

/** The owners in the colours the map shows: their own, or those of the diplomacy it is showing. */
export function mapTable(table: Table): Table {
  const { shown, country } = useDiplomacyMapStore.getState();
  if (shown === null) return table;
  const standings = lastAnswer(usePageStore.getState().held, "standings", null);
  if (standings === undefined || (shown === "opinion" && country === null)) return table;
  return coloured([table, standings, shown, country], () =>
    shown === "opinion" && country !== null
      ? byOpinion(table, standings, country)
      : byBloc(table, standings),
  );
}
