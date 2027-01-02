import type { FocusEvent, KeyboardEvent, ReactElement, RefObject } from "react";
import { afterEach, expect, it, vi } from "vitest";

vi.mock("react", async () => (await import("../test/hookHost")).hostedReact());

import { hookHost } from "../test/hookHost";
import { Dialog } from "./Dialog";

type Drawn = ReactElement<{
  ref: RefObject<unknown>;
  onFocus?(e: FocusEvent): void;
  onKeyDown(e: KeyboardEvent): void;
}>;

afterEach(() => vi.unstubAllGlobals());

it("takes the focus a control had when that is taken away, so its keys go on working", () => {
  const page = Object.assign(new EventTarget(), { body: {}, activeElement: null as unknown });
  vi.stubGlobal("document", page);
  const { render } = hookHost(
    () => Dialog({ label: "Add", onClose: () => undefined, children: null }) as Drawn,
  );
  const drawn = render();
  const dialog = {
    isConnected: true,
    tabIndex: -1,
    contains: () => true,
    closest: () => dialog,
    hasAttribute: () => true,
    querySelector: () => null,
    querySelectorAll: () => [],
    focus: vi.fn(),
  };
  drawn.props.ref.current = dialog;
  const list = { isConnected: true };
  page.activeElement = list;
  drawn.props.onFocus?.({ target: list } as never);
  render();
  expect(dialog.focus).not.toHaveBeenCalled();

  list.isConnected = false;
  page.activeElement = page.body;
  render();
  expect(dialog.focus).toHaveBeenCalledOnce();
});

it("takes the focus back from a field that Enter leaves, so Escape still closes it", () => {
  const page = Object.assign(new EventTarget(), { body: {}, activeElement: null as unknown });
  vi.stubGlobal("document", page);
  const { render } = hookHost(
    () => Dialog({ label: "Add", onClose: () => undefined, children: null }) as Drawn,
  );
  const drawn = render();
  const dialog = { focus: vi.fn(), contains: () => true };
  drawn.props.ref.current = dialog;
  const enter = { key: "Enter", repeat: false, target: {}, preventDefault: () => undefined };

  page.activeElement = enter.target;
  drawn.props.onKeyDown(enter as never);
  expect(dialog.focus).not.toHaveBeenCalled();
  page.activeElement = page.body;
  drawn.props.onKeyDown(enter as never);
  expect(dialog.focus).toHaveBeenCalledOnce();
});

it("submits its form once for Enter, and keeps that Enter from the button that gets the focus back", () => {
  const button = { isConnected: true, parentElement: null, focus: vi.fn() };
  const page = Object.assign(new EventTarget(), { activeElement: button });
  vi.stubGlobal("document", page);
  const { render, unmount } = hookHost(
    () => Dialog({ label: "Fit", onClose: () => undefined, children: null }) as Drawn,
  );
  const drawn = render();
  const requestSubmit = vi.fn();
  const form = { querySelector: () => ({ disabled: false }), requestSubmit };
  const dialog = { querySelector: () => form };
  drawn.props.ref.current = dialog;

  // The browser turns a keydown nothing prevented into a press of what then has the focus.
  const preventDefault = vi.fn();
  drawn.props.onKeyDown({ key: "Enter", repeat: false, target: dialog, preventDefault } as never);
  expect(requestSubmit).toHaveBeenCalledOnce();
  expect(preventDefault).toHaveBeenCalledOnce();

  unmount();
  expect(button.focus).toHaveBeenCalledOnce();
  const pressesButton = (repeat: boolean) =>
    page.dispatchEvent(
      Object.assign(new Event("keydown", { cancelable: true }), { key: "Enter", repeat }),
    );
  expect(pressesButton(true)).toBe(false);
  expect(pressesButton(true)).toBe(false);
  page.dispatchEvent(new Event("keyup"));
  expect(pressesButton(false)).toBe(true);
  expect(pressesButton(true)).toBe(true);
});

it("doesn't take the repeats of the Enter that opened it for an answer", () => {
  const page = Object.assign(new EventTarget(), { activeElement: null });
  vi.stubGlobal("document", page);
  hookHost(
    () => Dialog({ label: "Fit", onClose: () => undefined, children: null }) as Drawn,
  ).render();

  const reachesDialog = (repeat: boolean) =>
    page.dispatchEvent(
      Object.assign(new Event("keydown", { cancelable: true }), { key: "Enter", repeat }),
    );
  expect(reachesDialog(true)).toBe(false);
  page.dispatchEvent(new Event("keyup"));
  expect(reachesDialog(false)).toBe(true);
});
