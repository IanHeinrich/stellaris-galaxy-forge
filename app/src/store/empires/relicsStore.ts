import { create } from "zustand";
import { applyOp } from "../editor/editorEdits";

/** The window on an empire's relics. */
export interface RelicsState {
  /** The empire it is open for; null while it is closed. */
  country: number | null;
  open(country: number): void;
  close(): void;
}

export const useRelicsStore = create<RelicsState>((set) => ({
  country: null,
  open: (country) => set({ country }),
  close: () => set({ country: null }),
}));

export function addRelic(country: number, relic: string): Promise<boolean> {
  return applyOp({ type: "AddRelic", country, relic });
}

export function removeRelic(country: number, relic: string): Promise<boolean> {
  return applyOp({ type: "RemoveRelic", country, relic });
}

/** Gives `relic` of country `from` to country `to`. */
export function moveRelic(relic: string, from: number, to: number): Promise<boolean> {
  return applyOp({ type: "MoveRelic", relic, from, to });
}
