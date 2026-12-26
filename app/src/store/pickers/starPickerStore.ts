import { create } from "zustand";
import type { Pt } from "../../lib/geometry/pt";
import { useGeneratorStore } from "../gameData/generatorStore";
import { hasGameData, useGameDataStore } from "../gameDataStore";

/** The stars the star picker lists. */
export type StarOffer =
  /** Every star class the generator can roll, each with what a system of it holds. */
  | { kind: "rolled" }
  /** These star classes. */
  | { kind: "classes"; keys: readonly string[] }
  /** These star bodies, by planet class. */
  | { kind: "types"; keys: readonly string[] };

/** What the star picker picks for. */
export type StarPicking =
  /** One star of `offer`, which `onPick` takes by its key. */
  | { kind: "one"; offer: StarOffer; onPick: (key: string) => void }
  /** The stars a shape's mix rolls among. */
  | { kind: "mix" }
  /**
   * A new system at the world point `at`, right-clicked at `anchor` in the map area, where the map
   * shows `perUnit` pixels to a world unit.
   */
  | { kind: "add"; at: Pt; anchor: Pt; perUnit?: Pt };

/** The star picker More stars… opens, for every field and menu that offers stars. */
export interface StarPickerState {
  /** Null while it is closed. */
  picking: StarPicking | null;
  query: string;
  /** The group being listed, null for all of them. */
  group: string | null;
  highlighted: string | null;
  /** Opens the picker on `highlighted`, with no search and every group listed. */
  open(picking: StarPicking, highlighted?: string | null): void;
  close(): void;
  /** The game data changed: an open picker keeps its star, and closes where there is none left. */
  noteGameData(): void;
  setQuery(query: string): void;
  setGroup(group: string | null): void;
  highlight(key: string | null): void;
}

export const useStarPickerStore = create<StarPickerState>((set, get) => ({
  picking: null,
  query: "",
  group: null,
  highlighted: null,
  open(picking, highlighted = null) {
    set({ picking, highlighted, query: "", group: null });
    // An add changes what the galaxy holds. The menu that adds a system has read it by now.
    if (picking.kind === "one" && picking.offer.kind === "rolled") {
      useGeneratorStore.getState().refreshPicks();
    }
  },
  close: () => set({ picking: null }),
  noteGameData() {
    const { picking, close } = get();
    if (picking === null) return;
    if (!hasGameData(useGameDataStore.getState())) close();
    else if (picking.kind === "add" || (picking.kind === "one" && picking.offer.kind === "rolled"))
      useGeneratorStore.getState().refreshPicks();
  },
  setQuery: (query) => set({ query }),
  setGroup: (group) => set({ group }),
  highlight: (highlighted) => set({ highlighted }),
}));
