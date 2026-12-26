import type { CSSProperties, ReactElement, ReactNode, RefObject } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { hookHost } from "../../test/hookHost";

vi.mock("zustand", () => import("../../test/zustandSnapshot"));
vi.mock("react", async () => {
  const react = (await (
    await import("../../test/hookHost")
  ).hostedReact()) as typeof import("react");
  return { ...react, useLayoutEffect: react.useEffect };
});

import { useMapChromeStore, type ContextTarget } from "../../store/mapChromeStore";
import { ContextMenu } from "./ContextMenu";

type Menu = ReactElement<{ frame: { ref: RefObject<unknown>; style: CSSProperties } }>;

const SYSTEM: ContextTarget = { kind: "system", id: 1 };
const ROWS: ContextTarget[] = [
  { kind: "bodyRow", system: 1, id: 2 },
  { kind: "fleetRow", system: 1, id: 3 },
];
/** The map area in a window 1000 by 700: under the top bar, and left of a dock 200 wide. */
const AREA = { left: 0, top: 40, right: 800, bottom: 660 };

/** The menu's box in the shell's tree, which puts the side it opened on round it. */
const boxOf = (tree: ReactNode) => (tree as ReactElement<{ children: Menu }>).props.children;

/** Where a menu 200 by 300 ends up in the window, for a right-click at `x`, `y` of the map area. */
function placedAt(x: number, y: number, target = SYSTEM) {
  useMapChromeStore.getState().openContextMenu({ target, x, y });
  const element = {
    offsetWidth: 200,
    offsetHeight: 300,
    parentElement: { getBoundingClientRect: () => AREA, clientWidth: 800, clientHeight: 620 },
    querySelectorAll: () => [],
  };
  const host = hookHost(() => {
    const tree = ContextMenu();
    boxOf(tree).props.frame.ref.current = element;
    return tree;
  });
  host.render();
  const { left, top, transform } = boxOf(host.render()).props.frame.style;
  expect(transform).toBeUndefined();
  return { left, top };
}

beforeEach(() => {
  const listeners = { addEventListener: vi.fn(), removeEventListener: vi.fn() };
  vi.stubGlobal("window", { ...listeners, innerWidth: 1000, innerHeight: 700 });
  vi.stubGlobal("document", listeners);
  vi.stubGlobal(
    "ResizeObserver",
    class {
      observe() {}
      disconnect() {}
    },
  );
});
afterEach(() => vi.unstubAllGlobals());

describe("the focus as a right-click menu closes", () => {
  it.each([
    [ROWS[0], 1],
    [SYSTEM, 0],
  ])("goes back to a row that opened it, and nowhere from the map: %o", (target, times) => {
    const focus = vi.fn();
    vi.stubGlobal("document", { ...document, activeElement: { isConnected: true, focus } });
    placedAt(100, 100, target);
    expect(focus).not.toHaveBeenCalled();
    useMapChromeStore.getState().closeContextMenu();
    expect(focus).toHaveBeenCalledTimes(times);
  });
});

describe("a right-click menu", () => {
  it("opens at the pointer, to its right", () => {
    expect(placedAt(100, 100)).toEqual({ left: 100, top: 140 });
  });

  it("goes over the dock where the window has the room", () => {
    expect(placedAt(750, 100)).toEqual({ left: 750, top: 140 });
  });

  it("opens left of the pointer where the window ends", () => {
    expect(placedAt(795, 100)).toEqual({ left: 595, top: 140 });
  });

  it("moves up from the bottom of the window", () => {
    expect(placedAt(100, 550)).toEqual({ left: 100, top: 392 });
  });

  it.each(ROWS)("opens left of the pointer on a row of the dock: $kind", (target) => {
    expect(placedAt(900, 100, target)).toEqual({ left: 700, top: 140 });
  });
});
