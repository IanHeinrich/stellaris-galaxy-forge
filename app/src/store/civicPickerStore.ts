import { create } from "zustand";
import type { CivicView } from "../generated/CivicView";
import type { CivicChip, CivicPickRow } from "../lib/empires/government";
import { useGameDataStore } from "./gameDataStore";
import { addCivic } from "./governmentEdits";
import { governmentPicker, type GovernmentPickerState } from "./governmentPicker";

/** The Add civic picker on an empire's page. */
export const useCivicPickerStore = create<
  GovernmentPickerState<CivicChip, CivicView, CivicPickRow>
>((set, get) =>
  governmentPicker(
    set,
    get,
    "civics",
    () => useGameDataStore.getState().civics.values(),
    (country, row) => addCivic(country, row.def.key),
    "entity.government.added",
  ),
);
