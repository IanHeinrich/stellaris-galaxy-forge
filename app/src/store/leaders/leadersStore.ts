import { create } from "zustand";

/** The window on an empire's leaders. */
export interface LeadersState {
  /** The empire it is open for; null while it is closed. */
  country: number | null;
  open(country: number): void;
  close(): void;
}

export const useLeadersStore = create<LeadersState>((set) => ({
  country: null,
  open: (country) => set({ country }),
  close: () => set({ country: null }),
}));
