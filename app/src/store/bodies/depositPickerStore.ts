import { create } from "zustand";
import * as ipc from "../../api/ipc";
import type { DepositChoice } from "../../generated/DepositChoice";
import {
  addedLine,
  addedName,
  type DepositAmount,
  type DepositChip,
  type DepositRow,
} from "../../lib/details/depositPicker";
import type { PickerTarget } from "../../lib/details/picker";
import { pickerSlice, stillOn, type PickerState } from "../pickers/pickerSlice";
import { usePlanetDataStore } from "./planetDataStore";

/** The deposit picker on a planet's page, and the add waiting on its warnings. */
export interface DepositPickerState extends PickerState<DepositChip, DepositChoice> {
  /** An add waiting for the user to confirm what the game will take away for it. */
  pending: { row: DepositRow; amount: DepositAmount; warnings: readonly string[] } | null;
  /**
   * Adds `amount` of `row` to the open body and says so; where the body has warnings for it, first
   * holds the add for `confirm` instead. Asking again for the amount being held confirms it.
   */
  add(row: DepositRow, amount: DepositAmount): Promise<void>;
  /** Makes the add waiting on its warnings. */
  confirm(): Promise<void>;
  /** Drops the add waiting on its warnings. */
  cancel(): void;
}

/** The types offered `target`'s body, with the pages of each asked for as they land. */
async function depositChoices(target: PickerTarget): Promise<DepositChoice[]> {
  const list = await ipc.getDepositChoices(target.planetClass, target.size, target.moon, [
    ...target.deposits,
  ]);
  usePlanetDataStore.getState().request({
    deposits: list.map((c) => c.key),
    modifiers: [],
    colonyTypes: [],
    anomalies: [],
    digSites: [],
  });
  return list;
}

export const useDepositPickerStore = create<DepositPickerState>((set, get) => {
  const slice = pickerSlice<DepositChip, DepositChoice>(set, get, {
    keyOf: (target) => [target.planetClass, target.size, target.moon, ...target.deposits].join("|"),
    read: depositChoices,
  });
  return {
    ...slice,
    pending: null,

    open(target) {
      if (get().target?.key !== target.key) set({ pending: null });
      return slice.open(target);
    },

    close() {
      slice.close();
      set({ pending: null });
    },

    reset() {
      slice.reset();
      set({ pending: null });
    },

    async add(row, amount) {
      const target = get().target;
      if (target === null) return;
      const warnings = target.addWarnings?.(amount.key) ?? [];
      if (warnings.length > 0 && get().pending?.amount.key !== amount.key) {
        set({ pending: { row, amount, warnings } });
        return;
      }
      set({ pending: null });
      if ((await target.edits.addDeposit(amount.key)) && stillOn(get(), target)) {
        get().say(addedLine(row, amount), addedName(row, amount));
      }
    },

    async confirm() {
      const pending = get().pending;
      if (pending !== null) await get().add(pending.row, pending.amount);
    },

    cancel() {
      set({ pending: null });
    },
  };
});
