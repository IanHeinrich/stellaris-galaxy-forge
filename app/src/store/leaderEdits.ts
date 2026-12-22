import { create } from "zustand";
import * as ipc from "../api/ipc";
import type { LeaderView } from "../generated/LeaderView";
import { useEditorStore } from "./editorStore";

/** The last level a raise took a leader to, by which their page tells a raise that brought no picks. */
export interface LeaderEditsState {
  raised: { leader: number; level: number } | null;
  /** Sets the level of `leader`, whom country `country` owns, with the trait picks a raise brings. */
  setLevel(country: number, leader: LeaderView, level: number): Promise<void>;
  clear(): void;
}

export const useLeaderEditsStore = create<LeaderEditsState>((set) => ({
  raised: null,

  async setLevel(country, { id, level: old }, level) {
    const applied = await useEditorStore
      .getState()
      .applyOp(() => ipc.leaderLevelOp(country, id, level));
    if (applied) set({ raised: level > old ? { leader: id, level } : null });
  },

  clear: () => set({ raised: null }),
}));
