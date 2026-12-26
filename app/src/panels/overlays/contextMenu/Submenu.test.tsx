import type { KeyboardEvent, ReactElement, ReactNode } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("react", async () => {
  const react = (await (await import("../../../test/hookHost")).hostedReact()) as object;
  return { ...react, useContext: () => "right" };
});
vi.mock("zustand", () => import("../../../test/zustandSnapshot"));
vi.mock("../usePlacedBeside", () => ({ usePlacedBeside: () => null }));

import { hookHost } from "../../../test/hookHost";
import { menuKeyDown } from "../../menuKeys";
import { Submenu } from "./Submenu";

/** A menu's box over `items`, some of them in a menu of their own inside it. */
interface Box {
  items: Item[];
  contains(other: unknown): boolean;
  querySelectorAll(): Item[];
}
interface Item {
  name: string;
  focus(): void;
  closest(): Box;
}

const page = Object.assign(new EventTarget(), { activeElement: null as Item | null });

const item = (name: string, menu: () => Box): Item => {
  const el = { name, focus: () => (page.activeElement = el), closest: menu };
  return el;
};

const inner: Box = {
  items: ["Planet", "Moon", "Asteroid"].map((name) => item(name, () => inner)),
  contains: (other) => other === inner,
  querySelectorAll: () => inner.items,
};
const [inspect, add, last] = ["Inspect", "Add", "Delete"].map((name) => item(name, () => outer));
const outer: Box = {
  items: [inspect, add, last],
  contains: (other) => other === outer || other === inner,
  querySelectorAll: () => [inspect, add, ...inner.items, last],
};

type Node = ReactElement<{
  ref?: { current: unknown };
  role?: string;
  children?: ReactNode;
  onClick?(e: object): void;
  onKeyDown?(e: KeyboardEvent): void;
}>;

/** The open submenu's list. */
function openList(): Node {
  const host = hookHost(() => Submenu({ label: "Add", children: null }) as Node);
  const parts = () => [host.render().props.children].flat() as Node[];
  parts()[0].props.onClick!({ detail: 1 });
  const list = parts()[1];
  list.props.ref!.current = inner;
  return list;
}

/** Presses `key` on what has the focus, in the submenu's list and then in the menu around it. */
function press(list: Node | null, key: string): string | undefined {
  let stopped = false;
  const e = { key, preventDefault: vi.fn(), stopPropagation: () => (stopped = true) } as object;
  list?.props.onKeyDown!(e as KeyboardEvent);
  if (!stopped) menuKeyDown(outer as unknown as HTMLElement, e as KeyboardEvent);
  return page.activeElement?.name;
}

beforeEach(() => vi.stubGlobal("document", page));
afterEach(() => vi.unstubAllGlobals());

describe("the keys in an open submenu", () => {
  it.each([
    ["ArrowUp", "Planet", "Asteroid"],
    ["ArrowDown", "Asteroid", "Planet"],
    ["ArrowDown", "Planet", "Moon"],
    ["Home", "Asteroid", "Planet"],
    ["End", "Planet", "Asteroid"],
  ])("%s from %s goes to %s", (key, from, to) => {
    const list = openList();
    inner.items.find(({ name }) => name === from)!.focus();
    expect(press(list, key)).toBe(to);
  });

  it("move over its entry in the menu around it, not into it", () => {
    add.focus();
    expect(press(null, "ArrowDown")).toBe("Delete");
    expect(press(null, "ArrowUp")).toBe("Add");
  });
});
