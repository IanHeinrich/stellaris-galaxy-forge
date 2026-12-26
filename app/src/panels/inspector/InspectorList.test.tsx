import type { ComponentProps } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("react", async () => (await import("../../test/hookHost")).hostedReact());
vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import { useInspectorStore } from "../../store/inspectorStore";
import { drawnButton, forgetDrawn, lastDrawn } from "../../test/drawn";
import { shown } from "../../test/elements";
import { elementStandIn, hookHost } from "../../test/hookHost";
import { FilterField } from "../parts";
import { InspectorList, type ListProps } from "./InspectorList";
import { useLandedEdits } from "../../store/pages/landedEditsStore";
import { byText } from "./listFilter";

const numbered = (n: number) => Array.from({ length: n }, (_, i) => `r${i + 1}`);

/** A list on a page, drawn again with each change to its props. */
function list(props: Partial<ListProps<string>>) {
  let now: ListProps<string> = {
    id: "test.list",
    items: [],
    itemKey: (item) => item,
    row: (item) => <i>{item}</i>,
    ...props,
  };
  const host = hookHost(() => {
    forgetDrawn();
    return shown(renderToStaticMarkup(<InspectorList {...now} />));
  });
  return (change: Partial<ListProps<string>> = {}) => {
    now = { ...now, ...change };
    return host.render();
  };
}

const BUTTON = elementStandIn();
const press = (name: string) =>
  (drawnButton(name).onClick as (e: unknown) => void)({ currentTarget: BUTTON });

function filter(query: string): void {
  const field = lastDrawn(({ type }) => type === FilterField, "the filter");
  (field as ComponentProps<typeof FilterField>).onChange(query);
}

const FILTER = { pick: byText((item: string) => [item]) };

beforeEach(() => {
  vi.stubGlobal("requestAnimationFrame", (run: () => void) => run());
  useInspectorStore.setState({ ...useInspectorStore.getInitialState() });
});

describe("the rows of a list", () => {
  it("shows eight, or what its page asks for, and the rest behind a button", () => {
    expect(list({ items: numbered(8) })()).toBe("r1 r2 r3 r4 r5 r6 r7 r8");
    const draw = list({ items: numbered(30) });
    expect(draw()).toBe("r1 r2 r3 r4 r5 r6 r7 r8 Show 22 more");
    press("Show 22 more");
    expect(draw()).toBe([...numbered(30), "Show fewer"].join(" "));
    press("Show fewer");
    expect(draw()).toBe("r1 r2 r3 r4 r5 r6 r7 r8 Show 22 more");
    expect(list({ items: numbered(6), limit: 5 })()).toBe("r1 r2 r3 r4 r5 Show 1 more");
  });

  it("says what of note the button hides", () => {
    const hidden = (items: readonly string[]) => (items.includes("r9") ? "one of them r9" : null);
    expect(list({ items: numbered(9), hidden })()).toContain("Show 1 more, one of them r9");
    expect(list({ items: numbered(9).reverse(), hidden })()).toContain("Show 1 more");
  });

  it("stays open through an edit, a page opened from it and back, and folded on other pages", () => {
    const draw = list({ items: numbered(12) });
    draw();
    press("Show 4 more");
    expect(draw({ items: numbered(12).slice(1) })).toMatch(/r12 Show fewer$/);

    const { open, popTo } = useInspectorStore.getState();
    open({ ref: { kind: "fleet", id: 5 }, label: "Fleet" });
    expect(list({ items: numbered(12) })()).toMatch(/r8 Show 4 more$/);
    popTo(0);
    expect(list({ items: numbered(12) })()).toMatch(/r12 Show fewer$/);
  });

  it("stands Add at its foot, under what an empty list says", () => {
    const add = <button type="button">+ Add</button>;
    expect(list({ add, items: numbered(9) })()).toMatch(/r8 Show 1 more \+ Add$/);
    expect(list({ add, empty: "None yet" })()).toBe("None yet + Add");
  });
});

/** An edit made on the page lands, or an answer it had read again. */
const landEdit = () => useLandedEdits.setState(({ brought }) => ({ brought: brought + 1 }));

describe("a row an edit adds", () => {
  it("shows whatever the button hides, until the filter changes", () => {
    const draw = list({ items: numbered(12), filter: FILTER });
    draw();
    const more = [...numbered(12), "new"];
    landEdit();
    expect(draw({ items: more })).toBe("r1 r2 r3 r4 r5 r6 r7 r8 new Show 4 more");
    expect(draw()).toBe("r1 r2 r3 r4 r5 r6 r7 r8 new Show 4 more");

    filter("r1");
    expect(draw()).toBe("r1 r10 r11 r12");
    landEdit();
    expect(draw({ items: [...more, "newer"] })).toBe("r1 r10 r11 r12 newer");
    filter("");
    expect(draw()).toBe("r1 r2 r3 r4 r5 r6 r7 r8 Show 6 more");
  });

  it("opens the folded group it is in", () => {
    const groups = [{ id: "n", title: "News", folded: true, has: (i: string) => i.includes("n") }];
    const draw = list({ items: [...numbered(2), "n1"], groups });
    expect(draw()).toMatch(/^r1 r2 ▸ News 1$/);
    landEdit();
    draw({ items: [...numbered(2), "n1", "n2"] });
    expect(draw()).toMatch(/News 2 n1 n2$/);
  });

  it("is none that comes without an edit, nor one that comes back once it was gone", () => {
    const draw = list({ items: numbered(12) });
    draw();
    expect(draw({ items: [...numbered(12), "read"] })).toMatch(/r8 Show 5 more$/);
    landEdit();
    expect(draw({ items: [...numbered(12), "new"] })).toMatch(/r8 new Show 4 more$/);
    draw({ items: numbered(12) });
    expect(draw({ items: [...numbered(12), "new"] })).toMatch(/r8 Show 5 more$/);
  });
});

describe("a list's filter", () => {
  it("shows from ten rows, folds what it finds, and says when it finds nothing", () => {
    expect(list({ items: numbered(9), filter: FILTER })()).toBe(
      "r1 r2 r3 r4 r5 r6 r7 r8 Show 1 more",
    );
    expect(() => lastDrawn(({ type }) => type === FilterField, "no filter")).toThrow();

    const draw = list({ items: numbered(30), filter: FILTER });
    draw();
    filter(" R2 ");
    expect(draw()).toBe("r2 r20 r21 r22 r23 r24 r25 r26 Show 3 more");
    filter("x");
    expect(draw()).toBe("Nothing here matches");
    expect(draw({ items: numbered(3) })).toBe("Nothing here matches");
  });

  it("finds rows in a folded group, whose heading goes meanwhile", () => {
    const groups = [{ id: "odd", title: "Odd", folded: true, has: (i: string) => i.endsWith("1") }];
    const draw = list({ items: numbered(11), groups, filter: FILTER });
    expect(draw()).toBe("r2 r3 r4 r5 r6 r7 r8 r9 Show 1 more ▸ Odd 2");
    filter("r11");
    expect(draw()).toBe("r11");
  });
});

it("lists its groups under their headings, each with a button of its own", () => {
  const groups = [
    { id: "b", title: "Bees", has: (i: string) => i.startsWith("b") },
    { id: "c", title: "Seas", has: (i: string) => i.startsWith("c") },
  ];
  const draw = list({ items: ["b1", "a1", "b2", "b3"], groups, limit: 2 });
  expect(draw()).toBe("a1 Bees b1 b2 Show 1 more");
});
