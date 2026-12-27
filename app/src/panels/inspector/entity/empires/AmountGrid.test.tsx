import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, expect, it, vi } from "vitest";

const columns = vi.hoisted(() => ({ now: 1 }));
vi.mock("./amountColumns", async (original) => ({
  ...(await original<typeof import("./amountColumns")>()),
  useAmountColumns: () => [{ current: null }, columns.now],
}));
vi.mock("zustand", () => import("../../../../test/zustandSnapshot"));

import { shown } from "../../../../test/elements";
import { columnsThatFit } from "./amountColumns";
import { AmountGrid } from "./AmountGrid";

const rows = Array.from({ length: 18 }, (_, i) => ({ resource: `r${i}`, name: `R${i}` }));
const draw = () =>
  renderToStaticMarkup(<AmountGrid id="test" rows={rows} row={({ name }) => <i>{name}</i>} />);

afterEach(() => vi.unstubAllGlobals());

it("shows the list's first eight in one column and all of them in two", () => {
  columns.now = 1;
  expect(draw()).toMatch(/^<div class="edit-grid amounts">/);
  expect(shown(draw())).toBe("R0 R1 R2 R3 R4 R5 R6 R7 Show 10 more");
  columns.now = 2;
  expect(draw()).toMatch(/^<div class="edit-grid amounts two">/);
  expect(shown(draw())).toBe(rows.map(({ name }) => name).join(" "));
});

/** A grid `width` wide, its fields 62 and its gaps 6, with a 20 wide icon before each name. */
function grid(width: number): HTMLElement {
  vi.stubGlobal("getComputedStyle", (of: unknown) =>
    of === box ? { gridTemplateColumns: "200px 62px", columnGap: "6px" } : { font: "13px Inter" },
  );
  vi.stubGlobal("document", {
    createElement: () => ({
      getContext: () => ({ font: "", measureText: (text: string) => ({ width: text.length * 7 }) }),
    }),
  });
  const label = { getBoundingClientRect: () => ({ left: 10 }) };
  const text = { getBoundingClientRect: () => ({ left: 30 }), parentElement: label };
  const box = { clientWidth: width, querySelector: () => text };
  return box as unknown as HTMLElement;
}

it("takes two columns only where the longest name fits beside both fields", () => {
  // Two names of 112 with their icons, two fields and three gaps.
  const names = ["Energy", "Volatile Motes12"];
  const needed = 2 * (112 + 20) + 2 * 62 + 3 * 6;
  expect(columnsThatFit(grid(needed), names)).toBe(2);
  expect(columnsThatFit(grid(needed - 1), names)).toBe(1);
  expect(columnsThatFit(grid(needed - 1), ["Energy"])).toBe(2);
});
