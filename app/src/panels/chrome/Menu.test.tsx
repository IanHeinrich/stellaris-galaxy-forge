import type { ReactElement, ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { elements } from "../../test/elements";
import { hookHost } from "../../test/hookHost";

vi.mock("react", async () => (await import("../../test/hookHost")).hostedReact());

import { ESCAPE } from "../keys";
import { menuItems } from "../menuKeys";
import { EyeRow, Menu } from "./Menu";

type Label = ReactElement<{ ref: { current: unknown }; onClick: () => void }, "button">;

const focused: string[] = [];
let onKey: ((e: object) => void) | null = null;

beforeEach(() => {
  focused.length = 0;
  onKey = null;
  vi.stubGlobal("window", {
    addEventListener: (type: string, listener: (e: object) => void) => {
      if (type === "keydown") onKey = listener;
    },
    removeEventListener: () => undefined,
  });
});
afterEach(() => vi.unstubAllGlobals());

/** A drop-down called Tools, opened, whose panel hands its `close` to `take`. */
function opened(take: (close: () => void) => void) {
  const host = hookHost(() =>
    Menu({
      label: "Tools",
      children: (close) => {
        take(close);
        return "the panel";
      },
    }),
  );
  const label = () => {
    const button = elements(host.render() as ReactNode).find((el) => el.type === "button") as Label;
    button.props.ref.current = { focus: () => focused.push("label") };
    return button;
  };
  label().props.onClick();
  const shows = () => renderToStaticMarkup(host.render() as ReactElement).includes("the panel");
  expect(shows()).toBe(true);
  return shows;
}

describe("a drop-down", () => {
  it("gives the focus back to its label before the command picked runs", () => {
    let close = () => undefined as void;
    const shows = opened((c) => (close = c));
    close();
    expect(focused).toEqual(["label"]);
    expect(shows()).toBe(false);
  });

  it("gives the focus back on Escape, unless a flyout in it took the press", async () => {
    const shows = opened(() => undefined);
    onKey!({ key: ESCAPE, defaultPrevented: true, stopPropagation: () => undefined });
    await Promise.resolve();
    expect(shows()).toBe(true);
    expect(focused).toEqual([]);

    onKey!({ key: ESCAPE, defaultPrevented: false, stopPropagation: () => undefined });
    await Promise.resolve();
    expect(focused).toEqual(["label"]);
    expect(shows()).toBe(false);
  });
});

describe("a row that is on or off", () => {
  it.each([
    [true, false, 'role="menuitemcheckbox" class="menu-item" aria-checked="true"'],
    ["mixed", false, 'role="menuitemcheckbox" class="menu-item" aria-checked="mixed"'],
    [false, true, 'role="menuitemradio" class="menu-item" aria-checked="false"'],
  ] as const)("says so: %s, one of a list: %s", (pressed, radio, said) => {
    const row = (
      <EyeRow pressed={pressed} radio={radio} onClick={() => undefined}>
        Lanes
      </EyeRow>
    );
    expect(renderToStaticMarkup(row)).toContain(said);
  });

  it("is among the rows the arrow keys move to", () => {
    const querySelectorAll = vi.fn(() => []);
    menuItems({ querySelectorAll } as unknown as HTMLElement);
    expect(querySelectorAll).toHaveBeenCalledWith('[role^="menuitem"]:not([disabled])');
  });
});
