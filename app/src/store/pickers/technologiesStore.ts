import { create } from "zustand";

/** The window on an empire's technologies. */
export interface TechnologiesState {
  /** The empire it is open for; null while it is closed. */
  country: number | null;
  /** The technology it opened on; null for none. */
  technology: string | null;
  /** It shows the tree in place of the list, until the app closes. */
  asTree: boolean;
  /** The tree has the room of the filters on the left too, until the app closes. */
  filtersHidden: boolean;
  open(country: number, technology?: string): void;
  close(): void;
  showAs(tree: boolean): void;
  hideFilters(hidden: boolean): void;
}

export const useTechnologiesStore = create<TechnologiesState>((set) => ({
  country: null,
  technology: null,
  asTree: false,
  filtersHidden: false,
  open: (country, technology) => set({ country, technology: technology ?? null }),
  close: () => set({ country: null, technology: null }),
  showAs: (asTree) => set({ asTree }),
  hideFilters: (filtersHidden) => set({ filtersHidden }),
}));
