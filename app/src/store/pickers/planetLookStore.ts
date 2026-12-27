import { create } from "zustand";

/** The window that changes how a planet looks. */
export interface PlanetLookState {
  /** The planet it is open for, and the system it was opened from; null while it is closed. */
  planet: { system: number; id: number } | null;
  open(system: number, id: number): void;
  close(): void;
}

export const usePlanetLookStore = create<PlanetLookState>((set) => ({
  planet: null,
  open: (system, id) => set({ planet: { system, id } }),
  close: () => set({ planet: null }),
}));
