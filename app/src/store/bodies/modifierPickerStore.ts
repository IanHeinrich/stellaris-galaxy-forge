import { create } from "zustand";
import type { ModifierChoice } from "../../generated/ModifierChoice";
import {
  addedModifierLine,
  type ModifierChip,
  type ModifierPickRow,
} from "../../lib/details/modifierPicker";
import { pickerSlice, stillOn, type PickerState } from "../pickers/pickerSlice";
import { registry } from "../gameData/registryReads";

/** How many days an add lasts: `null` for ever, "wrong" while the player has typed no such number. */
export type AddDays = number | null | "wrong";

/** The modifier picker on a planet's page, and how long its next add lasts, each opening for good at first. */
export interface ModifierPickerState extends PickerState<ModifierChip, ModifierChoice> {
  days: AddDays;
  setDays(days: AddDays): void;
  /**
   * Adds `row` to the open body for the days set, where its source can time one, and says so.
   * Nothing while those are wrong.
   */
  add(row: ModifierPickRow): Promise<void>;
}

export const useModifierPickerStore = create<ModifierPickerState>((set, get) => {
  const slice = pickerSlice<ModifierChip, ModifierChoice>(set, get, {
    keyOf: () => "",
    read: () => registry("modifierChoices"),
    addsOnce: true,
  });
  return {
    ...slice,
    days: null,

    open(target) {
      if (get().target?.key !== target.key) set({ days: null });
      return slice.open(target);
    },

    close() {
      slice.close();
      set({ days: null });
    },

    reset() {
      slice.reset();
      set({ days: null });
    },

    setDays(days) {
      set({ days });
    },

    async add(row) {
      const target = get().target;
      if (target === null) return;
      const days = target.edits.timedModifiers ? get().days : null;
      if (days === "wrong") return;
      if ((await target.edits.addModifier(row.choice, days)) && stillOn(get(), target)) {
        get().say(addedModifierLine(row, days), row.label);
      }
    },
  };
});
