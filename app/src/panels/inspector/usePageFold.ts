import { refKey, useInspectorStore, type InspectorState } from "../../store/inspectorStore";

const pageKeyOf = ({ stack }: Pick<InspectorState, "stack">) => refKey(stack[stack.length - 1].ref);

/** What tells the page on top from any other, to remember what was opened on it. */
export function usePageKey(): string {
  return useInspectorStore(pageKeyOf);
}

/**
 * Whether the part `id` of the page on top is folded, and what opens or folds it. It starts as
 * `folded` says on every page, and a change is remembered for that page alone, through its edits
 * and the pages opened from it, until another document opens.
 */
export function usePageFold(id: string, folded: boolean): [folded: boolean, toggle: () => void] {
  const key = `${id}@${usePageKey()}`;
  const now = useInspectorStore((s) => s.groups[key] ?? folded);
  const toggleGroup = useInspectorStore((s) => s.toggleGroup);
  return [now, () => toggleGroup(key, folded)];
}

/** Opens the part `id` of the page on top, one that starts folded. */
export function openPageFold(id: string): void {
  const state = useInspectorStore.getState();
  const key = `${id}@${pageKeyOf(state)}`;
  if (state.groups[key] ?? true) state.toggleGroup(key, true);
}
