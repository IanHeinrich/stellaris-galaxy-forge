import { useLayoutEffect, useRef, useState, type RefObject } from "react";

type Columns = 1 | 2;

/** How many columns of `names`, each with its field, fit across `grid`, by what it draws now. */
export function columnsThatFit(grid: HTMLElement, names: readonly string[]): Columns {
  const text = grid.querySelector<HTMLElement>(".label-text");
  const pen = document.createElement("canvas").getContext("2d");
  if (text === null || text.parentElement === null || pen === null) return 1;
  pen.font = getComputedStyle(text).font;
  const longest = Math.max(...names.map((name) => pen.measureText(name).width));
  const icon = text.getBoundingClientRect().left - text.parentElement.getBoundingClientRect().left;
  const { gridTemplateColumns, columnGap } = getComputedStyle(grid);
  const field = parseFloat(gridTemplateColumns.split(" ").at(-1) ?? "");
  const needed = 2 * (Math.ceil(longest) + icon + field) + 3 * parseFloat(columnGap);
  return needed <= grid.clientWidth ? 2 : 1;
}

/** The columns a grid of `names` takes, before it is first seen and as it changes width. */
export function useAmountColumns(
  names: readonly string[],
): [grid: RefObject<HTMLDivElement | null>, columns: Columns] {
  const grid = useRef<HTMLDivElement>(null);
  const [columns, setColumns] = useState<Columns>(1);
  const listed = names.join("\n");
  useLayoutEffect(() => {
    const box = grid.current;
    if (box === null) return;
    const fit = () => setColumns(columnsThatFit(box, listed.split("\n")));
    fit();
    const observer = new ResizeObserver(fit);
    observer.observe(box);
    return () => observer.disconnect();
  }, [listed]);
  return [grid, columns];
}
