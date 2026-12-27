import type { ReactNode } from "react";
import { Group } from "./parts";

/**
 * A section of a page of many, with the rows of an edit block under a heading that folds it.
 * `tail` says at the right what it holds, for one that starts `folded`.
 */
export function FoldBlock({
  children,
  ...group
}: {
  /** Names the section on its page, which remembers under it whether it was opened. */
  id: string;
  title: string;
  tail?: string;
  folded?: boolean;
  children: ReactNode;
}) {
  return (
    <Group {...group} className="fold-block">
      <div className="edit-grid">{children}</div>
    </Group>
  );
}
