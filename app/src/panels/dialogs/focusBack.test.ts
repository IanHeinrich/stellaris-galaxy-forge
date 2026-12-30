import type { FocusEvent, KeyboardEvent, ReactElement, RefObject } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("react", async () => (await import("../../test/hookHost")).hostedReact());

import { pressKey } from "../../store/commands";
import { openFixtureSave } from "../../store/editorFixture";
import { useEditorStore } from "../../store/editorStore";
import { focusReturning } from "../../store/app/focusReturning";
import { useSceneStore } from "../../store/sceneStore";
import { resetStores } from "../../store/storeFixture";
import { hookHost } from "../../test/hookHost";
import { Dialog } from "../Dialog";
import { focusLeft, type Place } from "../focusLeft";
import { followFocus, useFocusThroughOff } from "./focusBack";

interface Control {
  name: string;
  disabled: boolean;
  isConnected: boolean;
  focus(): void;
  contains(other: unknown): boolean;
  closest(): Control | null;
  getAttribute(name: string): string | null;
  parentElement: object | null;
  previousElementSibling: null;
}

type Drawn = ReactElement<{
  ref: RefObject<unknown>;
  onFocus?(e: FocusEvent): void;
  onKeyDown(e: KeyboardEvent): void;
}>;

const body = { name: "page" };
const listeners = new Map<string, Set<(e: object) => void>>();
const page = {
  body,
  activeElement: body as { name: string },
  addEventListener: (type: string, listener: (e: object) => void) => {
    listeners.set(type, (listeners.get(type) ?? new Set()).add(listener));
  },
  removeEventListener: (type: string, listener: (e: object) => void) =>
    void listeners.get(type)?.delete(listener),
  getElementById: (id: string) => (id === "owners" ? owners : null),
};
const fire = (type: string, target: object, over: object = {}) => {
  for (const listener of [...(listeners.get(type) ?? [])]) listener({ target, ...over });
};
const focused = () => page.activeElement.name;

/** What each change of a `disabled` on the page calls. */
let changes = new Set<() => void>();

function control(name: string, inside: Control | null = null): Control {
  const el: Control = {
    name,
    disabled: false,
    isConnected: true,
    focus() {
      if (el.disabled) return;
      page.activeElement = el;
      fire("focusin", el);
    },
    contains: (other) => other === el,
    closest: () => inside,
    getAttribute: () => null,
    parentElement: null,
    previousElementSibling: null,
  };
  return el;
}
const owners = control("the list of owners");

/** Turns `el` on or off, which takes the focus from one that is off. */
function setDisabled(el: Control, disabled: boolean): void {
  el.disabled = disabled;
  if (disabled && page.activeElement === el) page.activeElement = body;
  for (const change of changes) change();
}

/** Opens a question with the focus on its Cancel, and answers what closes it. */
function question(): () => void {
  const { render, unmount } = hookHost(
    () => Dialog({ label: "Restore?", onClose: () => undefined, children: null }) as Drawn,
  );
  const drawn = render();
  drawn.props.ref.current = null;
  control("Cancel").focus();
  return () => {
    page.activeElement = body;
    unmount();
  };
}

let stop: () => void;

beforeEach(() => {
  listeners.clear();
  changes = new Set();
  page.activeElement = body;
  vi.stubGlobal("document", page);
  vi.stubGlobal(
    "MutationObserver",
    class {
      constructor(private readonly change: () => void) {}
      observe() {
        changes.add(this.change);
      }
      disconnect() {
        changes.delete(this.change);
      }
    },
  );
  stop = followFocus();
});
afterEach(() => {
  stop();
  vi.unstubAllGlobals();
});

/** An element that takes the focus only where it is lent, within what `inside` names. */
function block(name: string, inside: readonly string[], holdsMap = false) {
  const lent = new Set<string>();
  const el = Object.assign(control(name), {
    tabIndex: -1,
    firstElementChild: null,
    hasAttribute: (attribute: string) => lent.has(attribute),
    setAttribute: (attribute: string) => void lent.add(attribute),
    removeAttribute: (attribute: string) => void lent.delete(attribute),
    addEventListener: () => undefined,
    closest: (of: string) => (inside.some((each) => of.includes(each)) ? el : null),
    querySelector: (of: string) => (holdsMap && of === ".map-host" ? {} : null),
  });
  return el;
}

describe("Enter on the map with a system selected", () => {
  beforeEach(async () => {
    resetStores();
    vi.stubGlobal("HTMLElement", class {});
    vi.stubGlobal("Element", class {});
    vi.stubGlobal("HTMLCanvasElement", class {});
    Object.assign(page, { querySelector: () => null });
    await openFixtureSave();
    await useEditorStore.getState().select(1);
  });
  const enter = () => {
    const held = { ctrlKey: false, metaKey: false, altKey: false, shiftKey: false };
    const target = page.activeElement as unknown as EventTarget;
    pressKey(
      { key: "Enter", ...held, target },
      { focusSearch: () => undefined, browseInitializers: () => undefined },
    );
    return useSceneStore.getState().scene;
  };

  it.each([
    ["cancelled", async () => undefined],
    ["left with its system added", () => useEditorStore.getState().select(2)],
  ])("shows it after a window from the map's menu is %s", async (_, leave) => {
    const area = block("the map's area", [], true);
    const item = control("Add a system…");
    item.parentElement = area;
    item.focus();
    const close = question();
    item.isConnected = false;
    await leave();
    close();
    expect(focused()).toBe("page");
    expect(enter()).toEqual({ kind: "system", id: useEditorStore.getState().selection[0] });
  });

  it("shows it from what a control over the map left the focus to, but not from the dock's", () => {
    const lendTo = (inside: string[]) => {
      page.activeElement = body;
      const el = block(`in ${inside.join()}`, inside);
      focusLeft([{ el } as unknown as Place]);
      expect(focused()).toBe(el.name);
      return enter();
    };
    expect(lendTo([".dock"])).toEqual({ kind: "galaxy" });
    expect(lendTo([])).toEqual({ kind: "system", id: 1 });
  });
});

describe("the focus as a question closes", () => {
  it("goes back to a button that was off meanwhile, and to its window until it is on again", () => {
    const open = control("Open");
    const restore = control("Restore…", open);
    restore.focus();
    fire("keydown", restore, { key: "Enter" });
    setDisabled(restore, true);
    const close = question();
    close();
    expect(focused()).toBe("Open");
    setDisabled(restore, false);
    expect(focused()).toBe("Restore…");
    expect(changes.size).toBe(0);
  });

  it("comes back to a button that what was picked in the question turns off for a while", () => {
    const star = control("Star 2");
    const slot = hookHost(() => useFocusThroughOff({ current: star as never }, star.disabled));
    slot.render();
    star.focus();
    question()();
    expect(focused()).toBe("Star 2");
    // The page still counts a button as focused as it is turned off, and drops it soon after.
    star.disabled = true;
    slot.render();
    page.activeElement = body;
    setDisabled(star, false);
    slot.render();
    expect(focused()).toBe("Star 2");
  });

  it("stays where the player went while the button was off", () => {
    const star = control("Star 2");
    const slot = hookHost(() => useFocusThroughOff({ current: star as never }, star.disabled));
    slot.render();
    star.focus();
    star.disabled = true;
    slot.render();
    page.activeElement = body;
    fire("pointerdown", { name: "map" });
    setDisabled(star, false);
    slot.render();
    expect(focused()).toBe("page");
  });

  it("goes to the row that took the button's place while the window was open", () => {
    const add = control("+ Add anomaly…");
    const row = Object.assign(control("Time Loop"), { hasAttribute: () => true });
    const section = {
      isConnected: true,
      closest: () => null,
      querySelector: () => null,
      firstElementChild: add,
      parentElement: null,
    };
    add.parentElement = section;
    add.focus();
    const close = question();
    add.isConnected = false;
    section.firstElementChild = row;
    close();
    expect(focused()).toBe("Time Loop");
  });

  it("goes back to the button once a second question closes too", () => {
    const confirm = control("Confirm");
    confirm.focus();
    setDisabled(confirm, true);
    question()();
    expect(focused()).toBe("page");
    const close = question();
    setDisabled(confirm, false);
    expect(focused()).toBe("Cancel");
    close();
    expect(focused()).toBe("Confirm");
  });

  it("goes back to a field that let go of it as it was picked from, without it opening its list", () => {
    const owner = control("Owner");
    owner.getAttribute = (name) => (name === "aria-controls" ? "owners" : null);
    const opened: boolean[] = [];
    owner.focus();
    fire("pointerdown", owners);
    page.activeElement = body;
    const close = question();
    const { focus } = owner;
    owner.focus = () => {
      opened.push(!focusReturning());
      focus();
    };
    close();
    expect(focused()).toBe("Owner");
    expect(opened).toEqual([false]);
    expect(focusReturning()).toBe(false);
  });

  it("stays on the page where the player had pressed the map since", () => {
    const owner = control("Owner");
    owner.focus();
    page.activeElement = body;
    fire("pointerdown", { name: "map" });
    question()();
    expect(focused()).toBe("page");
  });

  it("is left alone once the player goes elsewhere before the button is on again", () => {
    const confirm = control("Confirm");
    confirm.focus();
    setDisabled(confirm, true);
    question()();
    fire("pointerdown", { name: "map" });
    setDisabled(confirm, false);
    expect(focused()).toBe("page");
  });
});
