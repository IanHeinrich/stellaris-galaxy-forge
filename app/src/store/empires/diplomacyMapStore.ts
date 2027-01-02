import { create } from "zustand";
import { byBloc, byOpinion, type Table } from "../../lib/empires/standings";
import { lastOf } from "../../lib/memo";
import { useMapChromeStore } from "../mapChromeStore";
import { lastAnswer, usePageStore } from "../pages/pageStore";

/** What the map colours the empires by while it shows diplomacy. */
export type ColourBy = "blocs" | "opinion";

/** The map of a save's diplomacy, and the grid of every two empires. */
export interface DiplomacyMapState {
  /** What the territories are coloured by; null while they have their own colours. */
  shown: ColourBy | null;
  /** The empire whose relations the colours tell; null before one is picked. */
  country: number | null;
  /** Whether the grid is open over the map. */
  grid: boolean;
  /** Colours the map, by the relations of `country` where one is given and by bloc otherwise. */
  show(country?: number): void;
  colourBy(by: ColourBy): void;
  pick(country: number): void;
  hide(): void;
  openGrid(): void;
  closeGrid(): void;
  reset(): void;
}

const CLOSED = { shown: null, country: null, grid: false } as const;

export const useDiplomacyMapStore = create<DiplomacyMapState>((set) => ({
  ...CLOSED,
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
