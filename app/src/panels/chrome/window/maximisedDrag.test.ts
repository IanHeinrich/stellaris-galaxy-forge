import { afterEach, beforeEach, expect, it, vi } from "vitest";

const startDragging = vi.hoisted(() => vi.fn(() => Promise.resolve()));
vi.mock("@tauri-apps/api/window", () => ({ getCurrentWindow: () => ({ startDragging }) }));

import { dragMaximisedOnMove } from "./maximisedDrag";

/** An element, on the bar's own ground or a button in it. */
class FakeElement {
  constructor(private readonly ground: boolean) {}
  hasAttribute(name: string): boolean {
    return this.ground && name === "data-tauri-drag-region";
  }
}
const BAR = new FakeElement(true);
const BUTTON = new FakeElement(false);

const page = new EventTarget();
/** Tauri's own listener, which drags on a first press and maximises or restores on a second. */
const tauri = vi.fn<() => void>();
let stop: () => void;

function send(type: string, target: FakeElement, init: Partial<MouseEvent>): void {
  const event = new Event(type, { cancelable: true });
  const fields = { button: 0, buttons: 0, clientX: 0, clientY: 0, target, ...init };
  for (const [key, value] of Object.entries(fields)) Object.defineProperty(event, key, { value });
  page.dispatchEvent(event);
}

beforeEach(() => {
  startDragging.mockClear();
  tauri.mockReset();
  vi.stubGlobal("window", page);
  vi.stubGlobal("Element", FakeElement);
  stop = dragMaximisedOnMove();
  page.addEventListener("mousedown", tauri);
});

afterEach(() => {
  stop();
  page.removeEventListener("mousedown", tauri);
  vi.unstubAllGlobals();
});

it("drags once the pointer has moved, not on the press", () => {
  send("mousedown", BAR, { detail: 1, clientX: 100 });
  send("mousemove", BAR, { buttons: 1, clientX: 102 });
  expect(tauri).not.toHaveBeenCalled();
  expect(startDragging).not.toHaveBeenCalled();
  send("mousemove", BAR, { buttons: 1, clientX: 106 });
  send("mousemove", BAR, { buttons: 1, clientX: 120 });
  expect(startDragging).toHaveBeenCalledTimes(1);
});

it("starts no drag when the button was let go", () => {
  send("mousedown", BAR, { detail: 1, clientX: 100 });
  send("mousemove", BAR, { buttons: 0, clientX: 140 });
  send("mousemove", BAR, { buttons: 1, clientX: 180 });
  expect(startDragging).not.toHaveBeenCalled();
});

it("leaves a double-click, and a press on a button, alone", () => {
  send("mousedown", BAR, { detail: 2 });
  send("mousedown", BUTTON, { detail: 1 });
  expect(tauri).toHaveBeenCalledTimes(2);
});
