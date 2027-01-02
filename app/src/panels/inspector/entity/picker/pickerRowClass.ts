import type { PickerItem } from "./PickerMenu";

/** The classes of a picker's row, in its menu or a browser's list. */
export function pickerRowClass(item: PickerItem): string {
  const plain = item.art === undefined ? " no-art" : "";
  return `dp-row${plain}${item.buttons.length > 1 ? " family" : ""}${item.off ? " off" : ""}`;
}
