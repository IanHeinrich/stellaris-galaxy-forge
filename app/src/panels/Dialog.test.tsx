import type { FocusEvent, ReactElement, RefObject } from "react";
import { afterEach, expect, it, vi } from "vitest";

vi.mock("react", async () => (await import("../test/hookHost")).hostedReact());

import { hookHost } from "../test/hookHost";
import { Dialog } from "./Dialog";

type Drawn = ReactElement<{
  ref: RefObject<unknown>;
  onFocus?(e: FocusEvent): void;
}>;

afterEach(() => vi.unstubAllGlobals());

it("takes the focus a control had when that is taken away, so its keys go on working", () => {
  const page = { body: {}, activeElement: null as unknown };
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
