import { create } from "zustand";

/** The window on an empire's technologies. */
export interface TechnologiesState {
  /** The empire it is open for; null while it is closed. */
  country: number | null;
  /** The technology it opened on; null for none. */
  technology: string | null;
  open(country: number, technology?: string): void;
  close(): void;
}

export const useTechnologiesStore = create<TechnologiesState>((set) => ({
  country: null,
  technology: null,
  open: (country, technology) => set({ country, technology: technology ?? null }),
  close: () => set({ country: null, technology: null }),
}));
