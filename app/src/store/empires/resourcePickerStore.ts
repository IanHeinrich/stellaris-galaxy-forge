import { create } from "zustand";
import type { StrategicResourceView } from "../../generated/StrategicResourceView";
import type { PickTarget } from "../../lib/details/picker";
import type { ResourcePickRow } from "../../lib/empires/storedResources";
import { useGameDataStore } from "../gameDataStore";
import { pickerSlice, type PickerState } from "../pickers/pickerSlice";

/** The empire page a picked resource gets a row on. */
export interface ResourceTarget extends PickTarget {
  /** The resources the page shows already. */
  shown: readonly string[];
  /** Takes the resource picked. */
  choose(resource: string): void;
}

/** The resource picker on an empire's page. A pick writes nothing: it hands over its key and closes. */
export interface ResourcePickerState extends PickerState<
  "All",
  StrategicResourceView,
  ResourceTarget
> {
  pick(row: ResourcePickRow): void;
}

export const useResourcePickerStore = create<ResourcePickerState>((set, get) => ({
  ...pickerSlice<"All", StrategicResourceView, ResourceTarget>(set, get, {
    keyOf: () => "",
    read: () => Promise.resolve(useGameDataStore.getState().strategicResources),
  }),

  pick(row) {
    const target = get().target;
    if (target === null) return;
    get().close();
    target.choose(row.resource);
  },
}));
