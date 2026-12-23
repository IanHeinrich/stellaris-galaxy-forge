import { create } from "zustand";
import type { LeaderTraitView } from "../generated/LeaderTraitView";
import type { LeaderView } from "../generated/LeaderView";
import type { PickTarget } from "../lib/details/picker";
import { t } from "../lib/i18n";
import { addLeaderTraitOp, type TraitChip, type TraitPickRow } from "../lib/leaderTraits";
import { useEditorStore } from "./editorStore";
import { useGameDataStore } from "./gameDataStore";
import { pickerSlice, stillOn, type PickerState } from "./pickerSlice";

/** The leader a picked trait goes to. */
export interface TraitTarget extends PickTarget {
  leader: LeaderView;
  /** The empire they work for. */
  country: number;
}

/** The trait picker on a leader's page. */
export interface TraitPickerState extends PickerState<TraitChip, LeaderTraitView, TraitTarget> {
  open(target: TraitTarget): void;
  /** Gives the open leader `row`'s trait, and says so. */
  add(row: TraitPickRow): Promise<void>;
}

export const useTraitPickerStore = create<TraitPickerState>((set, get) => ({
  ...pickerSlice<TraitChip, LeaderTraitView, TraitTarget>(set, get, {
    keyOf: () => "traits",
    read: () => Promise.resolve([...useGameDataStore.getState().leaderTraits.values()]),
    loggedAs: "leader trait choices",
  }),

  open(target) {
    get().openOn(target);
    void get().load(target);
  },

  async add(row) {
    const target = get().target;
    if (target === null) return;
    const op = addLeaderTraitOp(target.leader.id, row.view);
    if ((await useEditorStore.getState().applyOp(op)) && stillOn(get(), target)) {
      set({ added: t("entity.trait_picker.added", { name: row.label }) });
    }
  },
}));
