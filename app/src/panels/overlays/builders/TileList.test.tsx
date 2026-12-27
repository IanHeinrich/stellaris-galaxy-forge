import type { ReactElement } from "react";
import { afterEach, expect, it, vi } from "vitest";

vi.mock("react", async () => ({
  ...(await (await import("../../../test/hookHost")).hostedReact()),
  useId: () => "id",
}));
vi.mock("zustand", () => import("../../../test/zustandSnapshot"));

import { hookHost } from "../../../test/hookHost";
import { TileList } from "./TileList";

afterEach(() => vi.unstubAllGlobals());

/** A list `height` high with the tile chosen at `at`, which stands 40 high. */
function listOf() {
  const box = {
    height: 200,
    scrollTop: 0,
    at: 500,
    getBoundingClientRect: () => ({ top: 0, bottom: box.height }),
    querySelector: () => ({
      getBoundingClientRect: () => ({
        top: box.at - box.scrollTop,
        bottom: box.at + 40 - box.scrollTop,
      }),
    }),
  };
  const watches: (() => void)[] = [];
  vi.stubGlobal(
    "ResizeObserver",
    class {
      constructor(private readonly resized: () => void) {}
      observe() {
        watches.push(this.resized);
        this.resized();
      }
      disconnect() {
        watches.splice(watches.indexOf(this.resized), 1);
      }
    },
  );
  let chosen = "a";
  const host = hookHost(() =>
    TileList({
      ref: { current: box as unknown as HTMLDivElement },
      label: "Emblems",
      tiles: ["a", "b"].map((key) => ({ key, label: key })),
      chosen,
      picture: () => null,
      onChoose: () => undefined,
    }),
  ) as { render(): ReactElement };
  host.render();
  return {
    box,
    choose(key: string, at: number) {
      chosen = key;
      box.at = at;
      host.render();
    },
    resize(height: number) {
      box.height = height;
      for (const watch of [...watches]) watch();
    },
  };
}

it("keeps the chosen tile in view as it opens, as its height changes and as another is chosen", () => {
  const { box, resize, choose } = listOf();
  expect(box.scrollTop).toBe(340);
  resize(100);
  expect(box.scrollTop, "a shorter list goes on down to it").toBe(440);
  box.scrollTop = 600;
  resize(120);
  expect(box.scrollTop, "and back up to one it has gone past").toBe(500);
  resize(300);
  expect(box.scrollTop, "but not for one in view").toBe(500);
  choose("b", 20);
  expect(box.scrollTop).toBe(20);
});
