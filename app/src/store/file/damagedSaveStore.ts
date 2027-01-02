import { create } from "zustand";
import { damagedPlace, type AppIssue } from "../../lib/issues";
import { issueKey, useIssuesStore } from "../issuesStore";

export interface DamagedSaveState {
  /**
   * Keys of the issues listed when the player put away the notice on the open save's damaged parts,
   * or null while they haven't.
   */
  dismissed: ReadonlySet<string> | null;
  dismiss(): void;
  /** Forgets it, as for a new document. */
  reset(): void;
}

export const useDamagedSaveStore = create<DamagedSaveState>((set) => ({
  dismissed: null,
  // What is damaged always joins the baseline, which keeps a part that an undo hides for a while.
  dismiss: () => set({ dismissed: useIssuesStore.getState().baseline }),
  reset: () => set({ dismissed: null }),
}));

/**
 * Whether `issue` was listed when the notice was put away with `dismissed`. A nebula goes by its
 * place among them, which an edit changes, and every damaged one is listed from the opening on.
 */
function wasListed(issue: AppIssue, dismissed: ReadonlySet<string>): boolean {
  return dismissed.has(issueKey(issue)) || damagedPlace(issue)?.startsWith("nebula ") === true;
}

/** Whether to say that the open save has a damaged part, one that wasn't listed at the last dismissal. */
export function useDamagedSaveShown(): boolean {
  const dismissed = useDamagedSaveStore((s) => s.dismissed);
  return useIssuesStore((s) =>
    s.issues.some(
      (issue) =>
        issue.code === "entry_skipped" && (dismissed === null || !wasListed(issue, dismissed)),
    ),
  );
}
