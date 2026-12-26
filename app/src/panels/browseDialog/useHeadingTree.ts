import { useState } from "react";
import type { GroupTreeProps } from "./GroupTree";

/**
 * The groups of a browser whose rows stand under headings: one for each `heading` gives among
 * `entries`, in the order they come. `tree` is undefined where they are all under one, and
 * `inGroup` says whether an entry is of the group picked, which is all of them while the one
 * picked is gone.
 */
export function useHeadingTree<T>(
  label: string,
  entries: readonly T[],
  heading: (entry: T) => string,
): { tree: GroupTreeProps | undefined; inGroup: (entry: T) => boolean } {
  const [picked, onSelect] = useState<string | null>(null);
  const counts = new Map<string, number>();
  for (const entry of entries) {
    const title = heading(entry);
    counts.set(title, (counts.get(title) ?? 0) + 1);
  }
  const selected = picked !== null && counts.has(picked) ? picked : null;
  const groups = [...counts].map(([title, count]) => ({ id: title, label: title, count }));
  return {
    tree:
      groups.length < 2 ? undefined : { label, groups, total: entries.length, selected, onSelect },
    inGroup: (entry) => selected === null || heading(entry) === selected,
  };
}
