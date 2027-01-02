import { afterEach, expect, it, vi } from "vitest";
import { keepInView } from "./keepInView";

afterEach(() => vi.unstubAllGlobals());

/** A pane with 500 pixels of details above the part, which can grow. */
function scrollingPane() {
  const watches = new Set<() => void>();
  class Watch {
    constructor(private readonly changed: () => void) {}
    observe() {
      watches.add(this.changed);
    }
    disconnect() {
      watches.delete(this.changed);
    }
  }
  vi.stubGlobal("ResizeObserver", Watch);
  vi.stubGlobal("MutationObserver", Watch);
  let above = 500;
  const pane = Object.assign(new EventTarget(), {
    scrollTop: 0,
    children: [{}],
    getBoundingClientRect: () => ({ top: 100 }),
  });
  const part = { getBoundingClientRect: () => ({ top: 100 + above - pane.scrollTop }) };
  return {
    pane,
    start: () => keepInView(pane as unknown as Element, part as unknown as Element),
    grow(by: number) {
      above += by;
      for (const changed of [...watches]) changed();
    },
  };
}

it("follows the part as what is above it loads", () => {
  const { pane, start, grow } = scrollingPane();
  start();
  expect(pane.scrollTop).toBe(500);
  grow(300);
  expect(pane.scrollTop).toBe(800);
});

it("lets go once the player scrolls, and when stopped", () => {
  for (const letGo of ["wheel", "stop"]) {
    const { pane, start, grow } = scrollingPane();
    const stop = start();
    if (letGo === "stop") stop();
    else pane.dispatchEvent(new Event(letGo));
    grow(300);
    expect(pane.scrollTop).toBe(500);
  }
});
