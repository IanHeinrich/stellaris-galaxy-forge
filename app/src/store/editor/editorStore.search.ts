import type { StoreApi } from "zustand";
import * as ipc from "../../api/ipc";
import type { SearchResult } from "../../generated/SearchResult";
import type { EditorState } from "../editorStore";
import { latest } from "../reads";

type SearchActions = Pick<
  EditorState,
  "runSearch" | "clearSearch" | "ringSystems" | "clearHeldRings"
>;

export function searchActions(
  set: StoreApi<EditorState>["setState"],
  get: StoreApi<EditorState>["getState"],
): SearchActions {
  const shown = latest();
  const unring = () => {
    if (get().searchRings.length > 0) set({ searchRings: [] });
  };
  return {
    async runSearch(text, limit) {
      const mine = shown.next();
      let result: SearchResult;
      try {
        result = await ipc.search(text, limit);
      } catch (e) {
        if (!shown.is(mine)) return null;
        unring();
        throw e;
      }
      if (!shown.is(mine)) return null;
      set({ searchRings: result.systems, heldRings: [], heldLabel: "" });
      return result;
    },

    clearSearch() {
      shown.next();
      unring();
    },

    ringSystems(ids, label) {
      shown.next();
      unring();
      set({
        heldRings: ids,
        heldLabel: label,
        framed: { ids, nonce: (get().framed?.nonce ?? 0) + 1 },
      });
    },

    clearHeldRings() {
      if (get().heldRings.length === 0) return false;
      set({ heldRings: [], heldLabel: "" });
      return true;
    },
  };
}
