import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("react", async () => (await import("../test/hookHost")).hostedReact());

import { hookHost } from "../test/hookHost";
import { useKeptFocus } from "./useKeptFocus";

const search = { focus: vi.fn(), tabIndex: 0 };
const dialog = { querySelector: () => search };
const inner = {
  current: {
    isConnected: true,
    closest: () => dialog,
    querySelector: () => null,
  } as unknown as HTMLElement,
};

/** The dialog with its focus on a group, which the page then loses when `gone`. */
function withGroupFocused() {
  const { render } = hookHost(() => useKeptFocus(inner));
  const group = { isConnected: true };
  const page = { body: {}, activeElement: group as unknown };
  vi.stubGlobal("document", page);
  render()({ target: group } as never);
  return { render, group, page };
}

beforeEach(() => search.focus.mockClear());

describe("the focus in a window whose rows are read again", () => {
  it("goes to the search when the group that had it is taken away", () => {
    const { render, group, page } = withGroupFocused();
    render();
    expect(search.focus).not.toHaveBeenCalled();

    group.isConnected = false;
    page.activeElement = page.body;
    render();
    render();
    expect(search.focus).toHaveBeenCalledOnce();
  });

  it("stays where the player has moved it since", () => {
    const { render, group, page } = withGroupFocused();
    group.isConnected = false;
    page.activeElement = {};
    render();
    expect(search.focus).not.toHaveBeenCalled();
  });
});
