import { create } from "zustand";

/** The window that changes an empire's name, flag and colours. */
export interface EmpireLookState {
  /** The empire it is open for; null while it is closed. */
  country: number | null;
  open(country: number): void;
  close(): void;
}

export const useEmpireLookStore = create<EmpireLookState>((set) => ({
  country: null,
  open: (country) => set({ country }),
  close: () => set({ country: null }),
}));
