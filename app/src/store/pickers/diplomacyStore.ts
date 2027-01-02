import { create } from "zustand";

/** The window on an empire's diplomacy. */
export interface DiplomacyState {
  /** The empire it is open for; null while it is closed. */
  country: number | null;
  /** The other empire it opened on; null for none. */
  other: number | null;
  open(country: number, other?: number): void;
  close(): void;
}

export const useDiplomacyStore = create<DiplomacyState>((set) => ({
  country: null,
  other: null,
  open: (country, other) => set({ country, other: other ?? null }),
  close: () => set({ country: null, other: null }),
}));
