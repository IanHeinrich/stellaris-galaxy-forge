import type { GovernmentView } from "../../generated/GovernmentView";
import type { PickRow, PickTarget } from "../../lib/details/picker";
import { t, type MessageKey } from "../../lib/i18n/index";
import { pickerSlice, stillOn, type PickerState } from "../pickers/pickerSlice";

/** The empire page a picked ethic or civic goes to. */
export interface GovernmentTarget extends PickTarget {
  country: number;
  /** The empire's government as the page shows it. */
  view: GovernmentView;
}

/** A picker of an empire's ethics or civics. It stays open after an add. */
export interface GovernmentPickerState<
  C extends string,
  T,
  Row extends PickRow,
> extends PickerState<C, T, GovernmentTarget> {
  /** Adds `row` to the open empire and says so. */
  add(row: Row): Promise<void>;
}

/**
 * The state and actions of a picker over the definitions `defs` gives. `addTo` sends the add and answers whether it was made; `added` is what is said then.
 */
export function governmentPicker<C extends string, T, Row extends PickRow>(
  set: (partial: Partial<GovernmentPickerState<C, T, Row>>) => void,
  get: () => GovernmentPickerState<C, T, Row>,
  defs: () => Iterable<T>,
  addTo: (country: number, row: Row) => Promise<boolean>,
  added: MessageKey,
): GovernmentPickerState<C, T, Row> {
  return {
    ...pickerSlice<C, T, GovernmentTarget>(set, get, {
      keyOf: () => "",
      read: () => Promise.resolve([...defs()]),
      addsOnce: true,
    }),

    async add(row) {
      const target = get().target;
      if (target === null) return;
      if ((await addTo(target.country, row)) && stillOn(get(), target)) {
        get().say(t(added, { name: row.label }), row.label);
      }
    },
  };
}
