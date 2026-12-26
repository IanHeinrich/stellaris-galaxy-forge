import type { ReactElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, expect, it, vi } from "vitest";

vi.mock("./useBeside", () => ({ useBeside: () => undefined }));
vi.mock("zustand", () => import("../../test/zustandSnapshot"));
vi.mock("react", async () => (await import("../../test/hookHost")).hostedReact());

import { drawnBy, drawnButton, lastDrawn } from "../../test/drawn";
import { hookHost } from "../../test/hookHost";
import { BrowseDialog } from "./BrowseDialog";
import { ListBox } from "./ListBox";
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
  expect(onChoose.mock.calls).toEqual([[false, false]]);
});

it("scrolls to the highlight as it moves, and not as the same rows are drawn again", () => {
  const scrolled = vi.fn();
  let highlighted = "a";
  const host = hookHost(() =>
    ListBox({
      label: "Stars",
      idPrefix: "star-",
      keys: ["a", "b"],
      highlighted,
      more: 0,
      renderRow: (key) => key,
      onHighlight: () => undefined,
      onChoose: () => undefined,
    }),
  );
  const list = host.render() as ReactElement<{ ref: { current: unknown } }>;
  list.props.ref.current = { querySelector: () => ({ scrollIntoView: scrolled }) };
  host.render();
  expect(scrolled).not.toHaveBeenCalled();
  highlighted = "b";
  host.render();
  expect(scrolled).toHaveBeenCalledTimes(1);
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
