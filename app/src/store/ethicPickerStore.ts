import { create } from "zustand";
import type { EthicView } from "../generated/EthicView";
import type { EthicPickRow } from "../lib/empires/government";
import { useGameDataStore } from "./gameDataStore";
import { addEthic } from "./governmentEdits";
import { governmentPicker, type GovernmentPickerState } from "./governmentPicker";

/** The Add ethic picker on an empire's page. */
export const useEthicPickerStore = create<GovernmentPickerState<"All", EthicView, EthicPickRow>>(
  (set, get) =>
    governmentPicker(
      set,
      get,
      "ethics",
      () => useGameDataStore.getState().ethics.values(),
      (country, row) => addEthic(country, row.def.key),
      "entity.government.added",
    ),
);
