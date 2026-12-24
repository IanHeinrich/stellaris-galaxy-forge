import type { CSSProperties, ReactElement, RefObject } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { hookHost } from "../../test/hookHost";

vi.mock("../../api/ipc");
vi.mock("../../api/events");
vi.mock("zustand", () => import("../../test/zustandSnapshot"));
vi.mock("react", async () => {
  const react = (await (
    await import("../../test/hookHost")
  ).hostedReact()) as typeof import("react");
  return { ...react, useLayoutEffect: react.useEffect };
});

import { useMapChromeStore } from "../../store/mapChromeStore";
import { ContextMenu } from "./ContextMenu";

type Menu = ReactElement<{ frame: { ref: RefObject<unknown>; style: CSSProperties } }>;

/** Where the menu ends up after a right-click at `x`, `y`, 200 by 300 in an 800 by 600 map. */
function placedAt(x: number, y: number) {
  useMapChromeStore.getState().openContextMenu({ target: { kind: "system", id: 1 }, x, y });
  const element = {
    offsetWidth: 200,
    offsetHeight: 300,
    parentElement: { clientWidth: 800, clientHeight: 600 },
    querySelectorAll: () => [],
  };
  const host = hookHost(() => {
    const menu = ContextMenu() as Menu;
    menu.props.frame.ref.current = element;
    return menu;
  });
  host.render();
  const { left, top } = host.render().props.frame.style;
  return { left, top };
}

beforeEach(() => {
  const listeners = { addEventListener: vi.fn(), removeEventListener: vi.fn() };
  vi.stubGlobal("window", listeners);
  vi.stubGlobal("document", listeners);
});
afterEach(() => vi.unstubAllGlobals());

describe("the map's right-click menu", () => {
  it("opens where it was asked for when it fits", () => {
    expect(placedAt(100, 100)).toEqual({ left: 100, top: 100 });
  });

  it("is moved in from the right edge", () => {
    expect(placedAt(750, 100)).toEqual({ left: 592, top: 100 });
  });

  it("is moved up from the bottom edge", () => {
    expect(placedAt(100, 550)).toEqual({ left: 100, top: 292 });
  });
});
