import { create } from "zustand";
import { useIssuesStore } from "./issuesStore";

export interface DamagedSaveState {
  /** Whether the player has put away the notice on the open save's damaged parts. */
  dismissed: boolean;
  dismiss(): void;
  /** Forgets it, as for a new document. */
  reset(): void;
}

export const useDamagedSaveStore = create<DamagedSaveState>((set) => ({
  dismissed: false,
  dismiss: () => set({ dismissed: true }),
  reset: () => set({ dismissed: false }),
}));

/** Whether to say that the open save has a damaged part. */
export function useDamagedSaveShown(): boolean {
  const damaged = useIssuesStore((s) => s.issues.some((issue) => issue.code === "entry_skipped"));
  const dismissed = useDamagedSaveStore((s) => s.dismissed);
  return damaged && !dismissed;
}
