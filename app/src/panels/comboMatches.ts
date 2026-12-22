import type { ComboItem } from "./ComboField";

/** The `items` a combo field lists for `query`, in their order: those whose name holds it, ignoring case. */
export function comboMatches(items: readonly ComboItem[], query: string): ComboItem[] {
  const needle = query.trim().toLowerCase();
  return items.filter((item) => item.label.toLowerCase().includes(needle));
}

/** The row highlighted before any arrow or hover: the first not passed over. */
export function firstHighlight(shown: readonly ComboItem[]): number {
  return Math.max(
    0,
    shown.findIndex((item) => !item.passedOver),
  );
}
