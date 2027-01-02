import type { ReactElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("zustand", () => import("../../test/zustandSnapshot"));
vi.mock("react", async () => (await import("../../test/hookHost")).hostedReact());

import { drawnBy, drawnButton, lastDrawn } from "../../test/drawn";
import { hookHost } from "../../test/hookHost";
import { BrowseDialog } from "./BrowseDialog";
import { ListBox, type ListBoxProps } from "./ListBox";
import type { BrowserKeys } from "./useBrowserKeys";
import { WindowFoot } from "./WindowFoot";

beforeEach(() => {
  vi.stubGlobal("HTMLElement", class {});
  vi.stubGlobal("document", { activeElement: null, addEventListener: () => undefined });
});

/** The component `element` is of, run as React runs it. */
function run(element: ReactElement): ReactElement {
  return (element.type as (props: unknown) => ReactElement)(element.props);
}

it("takes its list's keys with the focus on the window itself", () => {
  const onHighlight = vi.fn();
  const onChoose = vi.fn();
  // Runs each component down to the window's own element.
  hookHost(() =>
    drawnBy(() => {
      let at = (
        <BrowseDialog
          title="Stars"
          onClose={() => undefined}
          searchLabel="Search"
          query=""
          onQuery={() => undefined}
          keys={["a", "b"]}
          rows={{ label: "Stars", idPrefix: "star-", renderRow: (key) => key }}
          highlighted="a"
          onHighlight={onHighlight}
          onChoose={onChoose}
          foot={null}
        />
      );
      while (typeof at.type === "function") at = run(at);
      return "";
    }),
  ).render();
  const window = lastDrawn(({ props }) => props.role === "dialog", "the window") as unknown as {
    ref: { current: unknown };
    onKeyDown(e: unknown): void;
  };
  const target = { querySelector: () => null, closest: () => null };
  window.ref.current = target;
  const press = (key: string) =>
    window.onKeyDown({
      key,
      shiftKey: false,
      target,
      repeat: false,
      preventDefault: () => undefined,
    });
  press("ArrowDown");
  expect(onHighlight.mock.calls).toEqual([["b"]]);
  press("Enter");
  expect(onChoose.mock.calls).toEqual([[false]]);
});

it("scrolls to the highlight as it moves, and not as the same rows or more are drawn", () => {
  const scrolled = vi.fn();
  let highlighted = "a";
  let more: string[] = [];
  const host = hookHost(() =>
    ListBox({
      label: "Stars",
      idPrefix: "star-",
      keys: ["a", "b", ...more],
      highlighted,
      renderRow: (key) => key,
      onHighlight: () => undefined,
      onChoose: () => undefined,
    }),
  );
  const list = host.render() as ReactElement<{ ref: { current: unknown } }>;
  list.props.ref.current = { querySelector: () => ({ scrollIntoView: scrolled }) };
  host.render();
  more = ["c"];
  host.render();
  expect(scrolled).not.toHaveBeenCalled();
  highlighted = "b";
  host.render();
  expect(scrolled).toHaveBeenCalledTimes(1);
});

it("draws again only the rows the highlight leaves and reaches", () => {
  const renderRow = (key: string) => key;
  let highlighted = "a";
  let button = 1;
  const host = hookHost(() =>
    ListBox({
      label: "Stars",
      idPrefix: "star-",
      keys: ["a", "b", "c", "d"],
      highlighted,
      button,
      renderRow,
      onHighlight: () => undefined,
      onChoose: () => undefined,
    }),
  );
  const rows = () => {
    const { children } = (host.render() as ReactElement<{ children: unknown[] }>).props;
    return children[1] as ReactElement<Record<string, unknown>>[];
  };
  const before = rows();
  highlighted = "c";
  button = 0;
  const after = rows();
  const changed = after.filter(({ props }, i) =>
    Object.keys(props).some((name) => !Object.is(props[name], before[i].props[name])),
  );
  expect(changed.map(({ key }) => key)).toEqual(["a", "c"]);
});

describe("a list of more rows than are drawn at first", () => {
  const ROWS = Array.from({ length: 831 }, (_, i) => `row ${i}`);

  /** The window on `ROWS`: how many of them it draws, and what a player does in it. */
  function long() {
    let highlighted: string | null = ROWS[0];
    let query = "";
    const host = hookHost(() =>
      BrowseDialog({
        title: "Modifiers",
        onClose: () => undefined,
        searchLabel: "Search",
        query,
        onQuery: () => undefined,
        keys: ROWS,
        rows: { label: "Modifiers", idPrefix: "m-", renderRow: (key) => key },
        highlighted,
        onHighlight: (key) => (highlighted = key),
        onChoose: () => undefined,
        foot: null,
      }),
    );
    const draw = () => {
      const window = host.render() as ReactElement<{
        keyboard: { list: BrowserKeys<string> };
      }>;
      return {
        list: lastDrawn(
          ({ type }) => type === ListBox,
          "the list",
        ) as unknown as ListBoxProps<string>,
        keyboard: window.props.keyboard.list,
      };
    };
    const drawn = () => drawnNow().list.keys.length;
    const drawnNow = () => {
      let now!: ReturnType<typeof draw>;
      drawnBy(() => {
        now = draw();
        return "";
      });
      return now;
    };
    return {
      drawn,
      scrollTo(scrollTop: number) {
        const { list } = drawnNow();
        const box = hookHost(() => ListBox(list)).render() as ReactElement<{
          onScroll(e: unknown): void;
        }>;
        const scrollHeight = list.keys.length * 30;
        box.props.onScroll({ currentTarget: { scrollTop, scrollHeight, clientHeight: 600 } });
      },
      step(by: number) {
        const { keyboard } = drawnNow();
        const at = keyboard.keys.indexOf(highlighted!);
        highlighted = keyboard.keys[at + by] ?? null;
      },
      search(text: string) {
        query = text;
      },
      last: () => drawnNow().list.keys.at(-1),
    };
  }

  it("draws more as the player scrolls near the end, down to the last", () => {
    const list = long();
    expect(list.drawn()).toBe(300);
    list.scrollTo(3000);
    expect(list.drawn()).toBe(300);
    list.scrollTo(7900);
    expect(list.drawn()).toBe(600);
    list.scrollTo(17_000);
    expect(list.drawn()).toBe(831);
    expect(list.last()).toBe("row 830");
    list.search("poor");
    expect(list.drawn(), "a new search starts short again").toBe(300);
  });

  it("lets the arrow keys go on past them, every row before the highlight drawn", () => {
    const list = long();
    list.step(299);
    list.step(1);
    expect(list.drawn()).toBe(600);
    list.step(530);
    expect(list.last()).toBe("row 830");
  });

  it("stays as long as it was when the highlight goes back up, until a new search", () => {
    const list = long();
    list.step(830);
    expect(list.drawn()).toBe(831);
    list.step(-532);
    expect(list.drawn()).toBe(831);
    list.search("poor");
    expect(list.drawn()).toBe(300);
  });
});

it("words the foot's first button and puts others between it and the action", () => {
  const back = vi.fn();
  const html = drawnBy(() =>
    renderToStaticMarkup(
      <WindowFoot cancel="Back" action="Place" disabled={false} onCancel={back} onAct={back}>
        <button type="button">Shuffle</button>
      </WindowFoot>,
    ),
  );
  expect([...html.matchAll(/<button[^>]*>([^<]*)</g)].map((m) => m[1])).toEqual([
    "Back",
    "Shuffle",
    "Place",
  ]);
  drawnButton("Back").onClick();
  expect(back).toHaveBeenCalledTimes(1);
});

it("shows another row's details from the top, and leaves the same row's where they were", () => {
  const pane = { scrollTop: 0 };
  let highlighted: string | null = "a";
  const host = hookHost(() =>
    BrowseDialog({
      title: "Stars",
      onClose: () => undefined,
      searchLabel: "Search",
      query: "",
      onQuery: () => undefined,
      keys: ["a", "b"],
      rows: { label: "Stars", idPrefix: "star-", renderRow: (key) => key },
      highlighted,
      onHighlight: () => undefined,
      onChoose: () => undefined,
      detail: <div className="browse-detail" />,
      foot: null,
    }),
  );
  const window = host.render() as ReactElement<{
    children: ReactElement<{ ref: { current: unknown } }>;
  }>;
  window.props.children.props.ref.current = { querySelector: () => pane };
  const scrolledAfter = (next: string | null) => {
    highlighted = next;
    host.render();
    return pane.scrollTop;
  };
  pane.scrollTop = 40;
  // Nothing is highlighted while the rows are read again.
  expect([scrolledAfter("a"), scrolledAfter(null), scrolledAfter("a")]).toEqual([40, 40, 40]);
  expect(scrolledAfter("b")).toBe(0);
});
