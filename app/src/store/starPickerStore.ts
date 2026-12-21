import { create } from "zustand";

/** The star picker a shape's Stars field opens: every star class the generator can roll. */
export interface StarPickerState {
  /** What it picks: one class, or the classes a mix ticks; null while it is closed. */
  picking: "one" | "mix" | null;
  query: string;
  /** The group being listed, null for all of them. */
  group: string | null;
  highlighted: string | null;
  /** Opens the picker on `highlighted`, with no search and every group listed. */
  open(picking: "one" | "mix", highlighted: string | null): void;
  close(): void;
  setQuery(query: string): void;
  setGroup(group: string | null): void;
  highlight(key: string): void;
}

export const useStarPickerStore = create<StarPickerState>((set) => ({
  picking: null,
  query: "",
  group: null,
  highlighted: null,
  open: (picking, highlighted) => set({ picking, highlighted, query: "", group: null }),
  close: () => set({ picking: null }),
  setQuery: (query) => set({ query }),
  setGroup: (group) => set({ group }),
  highlight: (highlighted) => set({ highlighted }),
}));
