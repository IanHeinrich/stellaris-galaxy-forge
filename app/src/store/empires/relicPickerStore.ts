import { create } from "zustand";
import type { RelicsView } from "../../generated/RelicsView";
import type { RelicView } from "../../generated/RelicView";
import type { PickTarget } from "../../lib/details/picker";
import type { RelicPickRow } from "../../lib/empires/relics";
import { t } from "../../lib/i18n/index";
import { applyOp } from "../editor/editorEdits";
import { pickerSlice, stillOn, type PickerState } from "../pickers/pickerSlice";

/** The empire page a picked relic goes to. */
export interface RelicTarget extends PickTarget {
  country: number;
  /** The relics as the page shows them. */
  view: RelicsView;
}

/** The Add relic picker on an empire's page. It stays open after an add. */
export interface RelicPickerState extends PickerState<"All", RelicView, RelicTarget> {
  /** Adds `row`'s relic to the open empire, or moves it there, and says so. */
  add(row: RelicPickRow): Promise<void>;
}

export const useRelicPickerStore = create<RelicPickerState>((set, get) => ({
  ...pickerSlice<"All", RelicView, RelicTarget>(set, get, { registry: (data) => data.relics }),

  async add({ def, from, label }) {
    const target = get().target;
    if (target === null) return;
    const { country } = target;
    const sent =
      from === null ? addRelic(country, def.key) : moveRelic(def.key, from.country, country);
    if ((await sent) && stillOn(get(), target)) {
      const said = from === null ? "entity.relic_picker.added" : "entity.relic_picker.moved";
      get().say(t(said, { name: label }), label);
    }
  },
}));

function addRelic(country: number, relic: string): Promise<boolean> {
  return applyOp({ type: "AddRelic", country, relic });
}

export function removeRelic(country: number, relic: string): Promise<boolean> {
  return applyOp({ type: "RemoveRelic", country, relic });
}

/** Gives `relic` of country `from` to country `to`. */
export function moveRelic(relic: string, from: number, to: number): Promise<boolean> {
  return applyOp({ type: "MoveRelic", relic, from, to });
}
