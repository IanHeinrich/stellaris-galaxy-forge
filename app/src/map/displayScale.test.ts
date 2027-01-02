import type { Application } from "pixi.js";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { drawnScale, followDisplayScale } from "./displayScale";

const resize = vi.fn();
const app = { renderer: { resize } } as unknown as Application;
const host = { clientWidth: 800, clientHeight: 600 } as HTMLElement;
let queries: { media: string; target: EventTarget }[];

function matchMedia(media: string): EventTarget {
  const target = new EventTarget();
  queries.push({ media, target });
  return target;
}

const view = { devicePixelRatio: 1, matchMedia };
const scale = (ratio: number) => (view.devicePixelRatio = ratio);
const changed = () => queries.at(-1)?.target.dispatchEvent(new Event("change"));

beforeEach(() => {
  resize.mockReset();
  queries = [];
  vi.stubGlobal("window", view);
});

afterEach(() => vi.unstubAllGlobals());

it("draws at the display's scale, up to twice the page's pixels", () => {
  const drawn = [1, 1.25, 1.5, 2, 3].map((ratio) => {
    scale(ratio);
    return drawnScale();
  });
  expect(drawn).toEqual([1, 1.25, 1.5, 2, 2]);
});

it("redraws each time the display's scale changes, until it is stopped", () => {
  scale(1);
  const stop = followDisplayScale(app, host);
  scale(1.5);
  changed();
  scale(1.25);
  changed();
  expect(resize.mock.calls).toEqual([
    [800, 600, 1.5],
    [800, 600, 1.25],
  ]);
  expect(queries.map((q) => q.media)).toEqual([
    "(resolution:1dppx)",
    "(resolution:1.5dppx)",
    "(resolution:1.25dppx)",
  ]);
  stop();
  changed();
  expect(resize).toHaveBeenCalledTimes(2);
});
