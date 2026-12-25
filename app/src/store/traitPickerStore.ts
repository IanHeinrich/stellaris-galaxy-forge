import { create } from "zustand";
import type { LeaderTraitView } from "../generated/LeaderTraitView";
import type { LeaderView } from "../generated/LeaderView";
import type { Op } from "../generated/Op";
import type { SpeciesTraitView } from "../generated/SpeciesTraitView";
import type { SpeciesView } from "../generated/SpeciesView";
import type { PickTarget } from "../lib/details/picker";
import { t } from "../lib/i18n";
import { addLeaderTraitOp, type TraitChip } from "../lib/leaders/leaderTraits";
import { addSpeciesTraitOp, type SpeciesTraitChip } from "../lib/leaders/speciesTraits";
import { useEditorStore } from "./editorStore";
import { useGameDataStore } from "./gameDataStore";
import { useOpCheckStore } from "./opCheckStore";
import { pickerSlice, stillOn, type PickerState } from "./pickerSlice";

/** The leader a picked trait goes to. */
export interface TraitTarget extends PickTarget {
  leader: LeaderView;
  /** The empire they work for. */
  country: number;
}

/** The species a picked trait goes to. */
export interface SpeciesTraitTarget extends PickTarget {
  species: SpeciesView;
}

/** The trait picker on the page of a leader or a species. */
export interface TraitPickerState<C extends string, V, G extends PickTarget> extends PickerState<
  C,
  V,
  G
> {
  open(target: G): void;
  /** Gives the open target `row`'s trait, and says so until the next edit, undo or redo. */
  add(row: { view: V; label: string }): Promise<void>;
}

function traitPicker<C extends string, V, G extends PickTarget>(source: {
  read(): Iterable<V>;
  op(target: G, view: V): Op;
  loggedAs: string;
}) {
  return create<TraitPickerState<C, V, G>>((set, get) => ({
    ...pickerSlice<C, V, G>(set, get, {
      keyOf: () => "traits",
      read: () => Promise.resolve([...source.read()]),
      loggedAs: source.loggedAs,
      addTakesRow: true,
    }),

    open(target) {
      get().openOn(target);
      void get().load(target);
    },

    async add(row) {
      const target = get().target;
      if (target === null) return;
      const applied = await useEditorStore.getState().applyOp(source.op(target, row.view));
      if (!applied || !stillOn(get(), target)) return;
      const { edits } = useOpCheckStore.getState();
      set({ added: t("entity.trait_picker.added", { name: row.label }) });
      const stop = useOpCheckStore.subscribe((now) => {
        if (now.edits === edits) return;
        stop();
        set({ added: null });
      });
    },
  }));
}

export const useTraitPickerStore = traitPicker<TraitChip, LeaderTraitView, TraitTarget>({
  read: () => useGameDataStore.getState().leaderTraits.values(),
  op: ({ leader }, view) => addLeaderTraitOp(leader.id, view),
  loggedAs: "leader trait choices",
});

export const useSpeciesTraitPickerStore = traitPicker<
  SpeciesTraitChip,
  SpeciesTraitView,
  SpeciesTraitTarget
>({
  read: () => useGameDataStore.getState().speciesTraits.values(),
  op: ({ species }, view) => addSpeciesTraitOp(species.id, view.key),
  loggedAs: "species trait choices",
});
