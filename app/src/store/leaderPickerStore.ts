import { create } from "zustand";
import * as ipc from "../api/ipc";
import type { LeaderView } from "../generated/LeaderView";
import type { PickTarget } from "../lib/details/picker";
import { t } from "../lib/i18n";
import { hireLeaderOp, type LeaderPickRow } from "../lib/leaderRoster";
import { leaderName } from "../lib/names";
import { useEditorStore } from "./editorStore";
import { leaderEntry, useInspectorStore } from "./inspectorStore";
import { useOpCheckStore } from "./opCheckStore";
import { pickerSlice, stillOn, type PickerState } from "./pickerSlice";

/** The empire page a picked leader joins. */
export interface LeaderTarget extends PickTarget {
  country: number;
  /** How many edits, undos and redos there have been, any of which may change the candidates. */
  edits: number;
}

/** The Add leader picker on an empire's page. What it reads is the empire's candidates. */
export interface LeaderPickerState extends PickerState<string, LeaderView, LeaderTarget> {
  open(target: LeaderTarget): void;
  /**
   * Hires `row`'s candidate and stays open, or adds a new leader of its class and opens their page.
   * Does nothing while another add runs, or until the candidates it left are read.
   */
  add(row: LeaderPickRow): Promise<void>;
}

/** Whether an add runs, or the candidates it left are still being read. */
let adding = false;

export const useLeaderPickerStore = create<LeaderPickerState>((set, get) => ({
  ...pickerSlice<string, LeaderView, LeaderTarget>(set, get, {
    keyOf: ({ country, edits }) => `${country}|${edits}`,
    read: async ({ country }) => (await ipc.getLeaderCandidates(country)).leaders,
    loggedAs: "leader candidates",
    addTakesRow: true,
  }),

  open(target) {
    get().openOn(target);
    get()
      .load(target)
      .catch(() => undefined);
  },

  async add({ pick, label }) {
    const target = get().target;
    if (target === null || adding) return;
    const { applyOp, addLeader } = useEditorStore.getState();
    adding = true;
    try {
      if (pick.kind === "candidate") {
        if (!(await applyOp(hireLeaderOp(pick.leader.id))) || !stillOn(get(), target)) return;
        set({ added: t("entity.leader_picker.hired", { name: label }) });
        const { edits } = useOpCheckStore.getState();
        await get()
          .load({ ...target, edits })
          .catch(() => undefined);
        return;
      }
      const added = await addLeader(target.country, pick.view.key);
      if (added === null || !stillOn(get(), target)) return;
      get().close();
      useInspectorStore.getState().open(leaderEntry(target.country, added.id, leaderName(added)));
    } finally {
      adding = false;
    }
  },
}));
