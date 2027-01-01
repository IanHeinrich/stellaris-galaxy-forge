import type { ReactNode } from "react";
import { InspectorList, LIST_LIMIT } from "../../InspectorList";
import { useAmountColumns } from "./amountColumns";

/**
 * Amounts by the game's own names, in two columns where the longest name fits and else in one,
 * which is as long as any other list.
 */
export function AmountGrid<T extends { resource: string; name: string }>({
  id,
  rows,
  limit = LIST_LIMIT,
  row,
}: {
  /** Names the list on its page. */
  id: string;
  rows: readonly T[];
  /** How many a single column shows before the button for the rest. */
  limit?: number;
  row: (row: T) => ReactNode;
}) {
  const [grid, columns] = useAmountColumns(rows.map(({ name }) => name));
  return (
    <div ref={grid} className={columns === 2 ? "edit-grid amounts two" : "edit-grid amounts"}>
      <InspectorList
        id={id}
        items={rows}
        itemKey={({ resource }) => resource}
        limit={columns === 2 ? Infinity : limit}
        row={row}
      />
    </div>
  );
}
