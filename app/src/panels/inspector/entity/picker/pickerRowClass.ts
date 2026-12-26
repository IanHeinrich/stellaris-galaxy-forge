import type { PickerItem } from "./PickerMenu";

/** The classes of a picker's row, in its menu or a browser's list. */
export function pickerRowClass(item: PickerItem): string {
  return `dp-row${item.buttons.length > 1 ? " family" : ""}${item.off ? " off" : ""}`;
}
