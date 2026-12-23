import { useState, type ReactNode } from "react";
import { MoreButton } from "../parts";
import { LIST_LIMIT } from "../rows";

/** The first rows of `list`, with the rest behind "show N more". */
export function FoldedRows<T>({ list, row }: { list: readonly T[]; row(item: T): ReactNode }) {
  const [all, setAll] = useState(false);
  const shown = all ? list : list.slice(0, LIST_LIMIT);
  return (
    <>
      {shown.map(row)}
      {shown.length < list.length && (
        <MoreButton count={list.length - shown.length} onClick={() => setAll(true)} />
      )}
    </>
  );
}
