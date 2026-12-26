import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  SUBMENU_CLOSE_MS,
  SubmenuAim,
  aimsAt,
  inTriangle,
  placeBeside,
  placeBesideRect,
} from "./menuAim";

/** A submenu to the right of an entry that the pointer left at (100, 50). */
const MENU = { left: 110, top: 20, right: 250, bottom: 220 };
const LEFT_AT = { x: 100, y: 50 };

describe("the pointer's aim at a submenu", () => {
  it("counts a point inside the triangle, whichever way it winds", () => {
    const [a, b, c] = [
      { x: 0, y: 0 },
      { x: 10, y: 0 },
      { x: 0, y: 10 },
    ];
    expect(inTriangle({ x: 2, y: 2 }, a, b, c)).toBe(true);
    expect(inTriangle({ x: 2, y: 2 }, a, c, b)).toBe(true);
    expect(inTriangle({ x: 8, y: 8 }, a, b, c)).toBe(false);
  });

  it("heads for the submenu down and across towards a lower item, not away from it", () => {
    expect(aimsAt({ x: 104, y: 70 }, LEFT_AT, MENU)).toBe(true);
    expect(aimsAt({ x: 96, y: 70 }, LEFT_AT, MENU)).toBe(false);
    expect(aimsAt({ x: 104, y: 10 }, LEFT_AT, MENU)).toBe(false);
  });

  it("reads a submenu on the left from its right side", () => {
    const left = { left: -50, top: 20, right: 90, bottom: 220 };
    expect(aimsAt({ x: 95, y: 70 }, LEFT_AT, left)).toBe(true);
    expect(aimsAt({ x: 105, y: 70 }, LEFT_AT, left)).toBe(false);
  });
});

describe("when a submenu opens and closes", () => {
  let open = false;
  let aim: SubmenuAim;

  beforeEach(() => {
    vi.useFakeTimers();
    open = false;
    aim = new SubmenuAim((next) => (open = next));
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it("opens as the pointer comes onto the entry, and not on a disabled one", () => {
    aim.enter(false);
    expect(open).toBe(false);
    aim.enter(true);
    expect(open).toBe(true);
  });

  it("closes a moment after the pointer leaves both", () => {
    aim.enter(true);
    aim.leave(LEFT_AT);
    vi.advanceTimersByTime(SUBMENU_CLOSE_MS - 1);
    expect(open).toBe(true);
    vi.advanceTimersByTime(1);
    expect(open).toBe(false);
  });

  it("stays open when the pointer reaches the submenu within the delay", () => {
    aim.enter(true);
    aim.leave(LEFT_AT);
    vi.advanceTimersByTime(SUBMENU_CLOSE_MS - 50);
    aim.enter(true);
    vi.advanceTimersByTime(SUBMENU_CLOSE_MS * 4);
    expect(open).toBe(true);
    expect(aim.closing).toBe(false);
  });

  it("waits longer while the pointer travels on towards the submenu, and closes once it stops", () => {
    aim.enter(true);
    aim.leave(LEFT_AT);
    for (let step = 1; step <= 5; step++) {
      vi.advanceTimersByTime(SUBMENU_CLOSE_MS - 50);
      aim.move({ x: 100 + step, y: 50 + step * 10 }, MENU);
    }
    expect(open).toBe(true);
    vi.advanceTimersByTime(SUBMENU_CLOSE_MS);
    expect(open).toBe(false);
  });

  it("does not wait for a pointer heading elsewhere", () => {
    aim.enter(true);
    aim.leave(LEFT_AT);
    vi.advanceTimersByTime(SUBMENU_CLOSE_MS - 50);
    aim.move({ x: 60, y: 90 }, MENU);
    vi.advanceTimersByTime(50);
    expect(open).toBe(false);
  });

  it("stays open on a click, whether the pointer opened it or is leaving", () => {
    aim.enter(true);
    aim.openNow();
    expect(open).toBe(true);
    aim.leave(LEFT_AT);
    aim.openNow();
    vi.advanceTimersByTime(SUBMENU_CLOSE_MS * 2);
    expect(open).toBe(true);
  });

  it("closes at once when asked, and a move after that opens nothing", () => {
    aim.enter(true);
    aim.closeNow();
    expect(open).toBe(false);
    aim.move({ x: 104, y: 70 }, MENU);
    vi.advanceTimersByTime(SUBMENU_CLOSE_MS);
    expect(open).toBe(false);
  });
});

describe("where a submenu or card goes beside its anchor", () => {
  const anchor = { left: 300, top: 100, right: 400, bottom: 122 };
  const size = { width: 200, height: 300 };

  it("opens on the right, over the anchor's edge by the overlap", () => {
    expect(placeBeside(anchor, 93, size, { width: 1000, height: 800 }, 2)).toEqual({
      left: 398,
      top: 93,
      side: "right",
    });
  });

  it("opens on the left near the right edge, still over the anchor's edge", () => {
    expect(placeBeside(anchor, 93, size, { width: 560, height: 800 }, 2)).toEqual({
      left: 102,
      top: 93,
      side: "left",
    });
  });

  it("keeps opening left under a parent that opened left, though the right has room", () => {
    const wide = { width: 1000, height: 800 };
    expect(placeBeside(anchor, 93, size, wide, 2, "left")).toEqual({
      left: 102,
      top: 93,
      side: "left",
    });
  });

  it("goes right under a parent that opened left when the left has no room", () => {
    const near = { left: 150, top: 100, right: 250, bottom: 122 };
    expect(placeBeside(near, 93, size, { width: 1000, height: 800 }, 2, "left").side).toBe("right");
  });

  it("moves up to stay above the bottom edge", () => {
    expect(placeBeside(anchor, 93, size, { width: 1000, height: 350 }).top).toBe(42);
  });
});

/** A point as an area with no size. */
const spot = (x: number, y: number) => ({ left: x, top: y, right: x, bottom: y });

describe("a dialog placed beside a point", () => {
  const SIZE = { width: 600, height: 400 };
  const WINDOW = { width: 1600, height: 1000 };

  it("goes left of a point mid-window, level with it", () => {
    expect(placeBesideRect(spot(800, 500), SIZE, WINDOW, 16)).toEqual({
      left: 184,
      top: 300,
      side: "left",
    });
  });

  it("goes right of a point near the left edge, and stays inside the top and bottom", () => {
    expect(placeBesideRect(spot(100, 20), SIZE, WINDOW, 16)).toEqual({
      left: 116,
      top: 8,
      side: "right",
    });
    expect(placeBesideRect(spot(100, 990), SIZE, WINDOW, 16).top).toBe(592);
  });

  it("stays left of a point near the right edge", () => {
    expect(placeBesideRect(spot(1550, 500), SIZE, WINDOW, 16)).toMatchObject({
      left: 934,
      side: "left",
    });
  });

  it("in a window too narrow for either side, takes the side with more room, inside the window", () => {
    const narrow = { width: 900, height: 700 };
    const left = placeBesideRect(spot(500, 350), SIZE, narrow, 16);
    expect(left).toMatchObject({ left: 8, side: "left" });

    const right = placeBesideRect(spot(300, 350), SIZE, narrow, 16);
    expect(right).toMatchObject({ left: 292, side: "right" });
    expect(right.left + SIZE.width).toBeLessThanOrEqual(narrow.width - 8);
  });
});

describe("a dialog placed beside an area", () => {
  const SIZE = { width: 600, height: 400 };
  const WINDOW = { width: 1600, height: 1000 };

  it("clears the whole area, level with its middle", () => {
    const area = { left: 700, top: 300, right: 900, bottom: 500 };
    expect(placeBesideRect(area, SIZE, WINDOW, 16)).toEqual({ left: 84, top: 200, side: "left" });
  });

  it("goes right of an area too near the left edge, and stays inside the window", () => {
    const area = { left: 500, top: 900, right: 700, bottom: 980 };
    expect(placeBesideRect(area, SIZE, WINDOW, 16)).toEqual({ left: 716, top: 592, side: "right" });
  });
});
