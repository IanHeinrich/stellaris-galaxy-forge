import { create } from "zustand";
import { issueKey, useIssuesStore } from "./issuesStore";

export interface DamagedSaveState {
  /** Keys of the issues listed when the player put away the notice on the open save's damaged parts. */
  dismissed: ReadonlySet<string>;
  dismiss(): void;
  /** Forgets it, as for a new document. */
  reset(): void;
}

const NONE: ReadonlySet<string> = new Set();

export const useDamagedSaveStore = create<DamagedSaveState>((set) => ({
  dismissed: NONE,
  // What is damaged always joins the baseline, which keeps a part that an undo hides for a while.
  dismiss: () => set({ dismissed: useIssuesStore.getState().baseline }),
  reset: () => set({ dismissed: NONE }),
}));

/** Whether to say that the open save has a damaged part, one that wasn't listed at the last dismissal. */
export function useDamagedSaveShown(): boolean {
  const dismissed = useDamagedSaveStore((s) => s.dismissed);
  return useIssuesStore((s) =>
    s.issues.some((issue) => issue.code === "entry_skipped" && !dismissed.has(issueKey(issue))),
  );
}
