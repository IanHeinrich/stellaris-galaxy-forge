import { describe, expect, it } from "vitest";
import { at } from "../../test/mapIntent";
import {
  click,
  LANE,
  LANE_EDGE,
  LINK,
  ONE,
  ZONE,
  ZONE_PORT,
  selectRecorder,
} from "./gestureFixture";
import { GestureModel } from "./GestureModel";
import type { MapInput, MapModel } from "./MapIntent";

describe("GestureModel", () => {
  it("clicks select a system, a lane, or clear both", () => {
    const intent = selectRecorder();
    const model = new GestureModel(intent);
    click(model, { system: 7 });
    click(model, { system: 8, zone: "port" });
    click(model, { edge: LANE_EDGE });
    click(model, {});
    expect(intent.calls).toEqual([
      ["select", 7],
      ["select", 8],
      ["selectLane", LANE],
      ["clearSelection"],
    ]);
  });

  it("a press that travels less than the threshold is a click, not a move", () => {
    const intent = selectRecorder();
    const model = new GestureModel(intent);
    model.handle(at("down", 10, 10, { system: 7 }));
    model.handle(at("move", 12, 12));
    expect(model.dragging()).toBe(false);
    model.handle(at("up", 12, 12));
    expect(intent.calls).toEqual([["select", 7]]);
  });

  it("a drag from the star moves it, previewing each point and committing the last", () => {
    const intent = selectRecorder();
    const model = new GestureModel(intent);
    model.handle(at("down", 10, 10, { system: 7 }));
    model.handle(at("move", 30, 30));
    expect(model.cursor()).toBe("grabbing");
    model.handle(at("move", 40, 45));
    model.handle(at("up", 40, 45));
    expect(model.cursor()).toBe("");
    expect(intent.calls).toEqual([
      ["previewMove", 7, 30, 30],
      ["previewMove", 7, 40, 45],
      ["commitMove", 7, 40, 45],
    ]);
  });

  it("a left drag on empty space neither pans nor moves a star it crosses, but draws a marquee", () => {
    const intent = selectRecorder();
    const model = new GestureModel(intent);
    model.handle(at("down", 10, 10));
    model.handle(at("move", 12, 12));
    model.handle(at("move", 30, 30));
    expect(model.cursor()).toBe("crosshair");
    model.handle(at("move", 50, 50, { system: 3 }));
    model.handle(at("up", 50, 50, { system: 3 }));
    expect(intent.calls.map(([name]) => name)).toEqual([
      "previewMarquee",
      "previewMarquee",
      "selectInRect",
      "endMarquee",
    ]);
  });

  it("a drag from the port grows a lane that snaps to the target and connects on release", () => {
    const intent = selectRecorder();
    const model = new GestureModel(intent);
    model.handle(at("down", 10, 10, { system: 7, zone: "port" }));
    model.handle(at("move", 30, 30));
    expect(model.cursor()).toBe("crosshair");
    const snap = { kind: "system", id: 9, valid: true } as const;
    model.handle(at("move", 60, 60, { snap }));
    model.handle(at("up", 60, 60, { snap }));
    expect(intent.calls).toEqual([
      ["previewLane", ONE, 30, 30, null],
      ["previewLane", ONE, 60, 60, snap],
      ["connect", ONE, snap],
      ["endLane"],
    ]);
  });

  it("shift-drag from the star also grows a lane", () => {
    const intent = selectRecorder();
    const model = new GestureModel(intent);
    const snap = { kind: "system", id: 9, valid: true } as const;
    model.handle(at("down", 10, 10, { system: 7, shift: true }));
    model.handle(at("move", 60, 60, { snap, shift: true }));
    model.handle(at("up", 60, 60, { snap, shift: true }));
    expect(intent.calls).toEqual([
      ["previewLane", ONE, 60, 60, snap],
      ["connect", ONE, snap],
      ["endLane"],
    ]);
  });

  it("a lane drag released on empty space or on an already-linked target connects nothing", () => {
    const intent = selectRecorder();
    const model = new GestureModel(intent);
    model.handle(at("down", 10, 10, { system: 7, zone: "port" }));
    model.handle(at("move", 30, 30));
    model.handle(at("up", 30, 30));
    const linked = { kind: "system", id: 9, valid: false } as const;
    model.handle(at("down", 10, 10, { system: 7, zone: "port" }));
    model.handle(at("move", 60, 60, { snap: linked }));
    model.handle(at("up", 60, 60, { snap: linked }));
    expect(intent.calls).toEqual([
      ["previewLane", ONE, 30, 30, null],
      ["endLane"],
      ["previewLane", ONE, 60, 60, linked],
      ["endLane"],
    ]);
  });

  it("the release uses the last previewed target, not the release event's pick", () => {
    const intent = selectRecorder();
    const model = new GestureModel(intent);
    model.handle(at("down", 10, 10, { system: 7, zone: "port" }));
    model.handle(at("move", 60, 60, { snap: { kind: "system", id: 9, valid: true } }));
    model.handle(at("up", 60, 60, { system: 9 }));
    expect(intent.calls.map((c) => c[0])).toEqual(["previewLane", "connect", "endLane"]);
  });

  it("shift-click or a click on the midpoint button cuts a lane", () => {
    const intent = selectRecorder();
    const model = new GestureModel(intent);
    click(model, { edge: LANE_EDGE, shift: true });
    click(model, { edge: LANE_EDGE, midpointHit: true });
    expect(intent.calls).toEqual([
      ["cut", LANE_EDGE],
      ["cut", LANE_EDGE],
    ]);
  });

  it("right-click opens the context menu for a system, a lane, a prevented pair or empty space, a lane before a pair", () => {
    const intent = selectRecorder();
    const model = new GestureModel(intent);
    const PREVENTED = { a: 3, b: 5 };
    for (const extra of [
      { system: 7 },
      { edge: LANE_EDGE },
      { edge: LANE_EDGE, prevented: PREVENTED },
      { prevented: PREVENTED },
      {},
    ]) {
      model.handle(at("down", 10, 20, { ...extra, button: 2 }));
      model.handle(at("up", 10, 20, { ...extra, button: 2 }));
    }
    expect(intent.calls).toEqual([
      ["contextMenu", { kind: "system", id: 7 }, 10, 20],
      ["contextMenu", { kind: "lane", lane: LANE }, 10, 20],
      ["contextMenu", { kind: "lane", lane: LANE }, 10, 20],
      ["contextMenu", { kind: "prevented", a: 3, b: 5 }, 10, 20],
      ["contextMenu", { kind: "space", x: 10, y: 20 }, 10, 20],
    ]);
  });

  it("idle cursor follows the pick: move on a star, crosshair on the port, pointer on the ×", () => {
    const intent = selectRecorder();
    const model = new GestureModel(intent);
    const cursorAt = (extra: Partial<MapInput>) => {
      model.handle(at("move", 5, 5, extra));
      return model.cursor();
    };
    expect(cursorAt({ system: 7 })).toBe("move");
    expect(cursorAt({ system: 7, shift: true })).toBe("crosshair");
    expect(cursorAt({ system: 7, zone: "port" })).toBe("crosshair");
    expect(cursorAt({ edge: LANE_EDGE, midpointHit: true })).toBe("pointer");
    expect(cursorAt({ edge: LANE_EDGE })).toBe("");
    expect(cursorAt({ edge: LINK, midpointHit: true })).toBe("pointer");
    expect(cursorAt({ edge: LINK })).toBe("");
    expect(cursorAt({ feZone: ZONE_PORT, zone: "port" })).toBe("crosshair");
    expect(cursorAt({ feZone: ZONE, shift: true })).toBe("crosshair");
    expect(cursorAt({})).toBe("");
  });

  it("reset mid-drag cancels the move or the rubber line and swallows the release", () => {
    const intent = selectRecorder();
    const model = new GestureModel(intent);
    model.handle(at("down", 10, 10, { system: 7 }));
    model.handle(at("move", 30, 30));
    expect(model.busy()).toBe(true);
    model.reset();
    expect(model.busy()).toBe(false);
    model.handle(at("up", 30, 30));
    model.handle(at("down", 10, 10, { system: 7, zone: "port" }));
    model.handle(at("move", 30, 30, { snap: { kind: "system", id: 9, valid: true } }));
    model.handle(at("cancel", 30, 30));
    model.handle(at("up", 30, 30, { snap: { kind: "system", id: 9, valid: true } }));
    expect(intent.calls).toEqual([
      ["previewMove", 7, 30, 30],
      ["cancelMove"],
      ["previewLane", ONE, 30, 30, { kind: "system", id: 9, valid: true }],
      ["endLane"],
    ]);
  });

  it("shift-click or ctrl-click toggles a system in the selection instead of replacing it", () => {
    const intent = selectRecorder();
    const model = new GestureModel(intent);
    click(model, { system: 7, shift: true });
    click(model, { system: 8, ctrl: true, selection: [7] });
    click(model, { ctrl: true, selection: [7, 8] });
    click(model, { shift: true, selection: [7, 8] });
    expect(intent.calls).toEqual([
      ["toggleSelect", 7],
      ["toggleSelect", 8],
    ]);
  });

  it("shift-drag on empty space draws a marquee and selects what it encloses on release", () => {
    const intent = selectRecorder();
    const model = new GestureModel(intent);
    model.handle(at("down", 50, 50, { shift: true }));
    model.handle(at("move", 30, 70, { shift: true }));
    expect(model.cursor()).toBe("crosshair");
    expect(model.busy()).toBe(true);
    model.handle(at("up", 20, 80, { shift: true }));
    model.handle(at("down", 10, 10, { shift: true }));
    model.handle(at("move", 40, 40, { shift: true }));
    model.handle(at("up", 40, 40, { shift: true, ctrl: true }));
    expect(intent.calls).toEqual([
      ["previewMarquee", 50, 50, 30, 70],
      ["selectInRect", 20, 50, 50, 80, "replace"],
      ["endMarquee"],
      ["previewMarquee", 10, 10, 40, 40],
      ["selectInRect", 10, 10, 40, 40, "add"],
      ["endMarquee"],
    ]);
  });

  it("a plain drag on empty space draws a marquee too, and one from a lane does not", () => {
    const intent = selectRecorder();
    const model = new GestureModel(intent);
    model.handle(at("down", 50, 50));
    model.handle(at("move", 30, 70));
    model.handle(at("up", 20, 80));
    model.handle(at("down", 10, 10, { edge: LANE_EDGE }));
    model.handle(at("move", 30, 30));
    model.handle(at("up", 30, 30));
    expect(intent.calls).toEqual([
      ["previewMarquee", 50, 50, 30, 70],
      ["selectInRect", 20, 50, 50, 80, "replace"],
      ["endMarquee"],
    ]);
  });

  it("shift-drag from a lane draws no marquee and does nothing", () => {
    const intent = selectRecorder();
    const model = new GestureModel(intent);
    model.handle(at("down", 10, 10, { edge: LANE_EDGE, shift: true }));
    model.handle(at("move", 30, 30, { shift: true }));
    model.handle(at("up", 30, 30, { shift: true }));
    expect(intent.calls).toEqual([]);
  });

  it("a drag on a star inside a multi-selection moves the whole group by the pointer offset", () => {
    const intent = selectRecorder();
    const model = new GestureModel(intent);
    const selection = [7, 8, 9];
    model.handle(at("down", 10, 10, { system: 8, selection }));
    model.handle(at("move", 30, 35, { selection }));
    expect(model.cursor()).toBe("grabbing");
    model.handle(at("up", 40, 45, { selection }));
    expect(intent.calls).toEqual([
      ["previewMoveGroup", selection, 20, 25],
      ["commitMoveGroup", selection, 30, 35],
    ]);
  });

  it("a drag on an unselected star moves only that star and leaves the selection alone", () => {
    const intent = selectRecorder();
    const model = new GestureModel(intent);
    const selection = [7, 8];
    model.handle(at("down", 10, 10, { system: 9, selection }));
    model.handle(at("move", 30, 30, { selection }));
    model.handle(at("up", 30, 30, { selection }));
    expect(intent.calls).toEqual([
      ["previewMove", 9, 30, 30],
      ["commitMove", 9, 30, 30],
    ]);
  });

  it("a port drag from a selected star in a multi-selection connects every selected system", () => {
    const intent = selectRecorder();
    const model = new GestureModel(intent);
    const selection = [7, 8];
    const snap = { kind: "system", id: 9, valid: true } as const;
    model.handle(at("down", 10, 10, { system: 7, zone: "port", selection }));
    model.handle(at("move", 60, 60, { snap, selection }));
    expect(model.cursor()).toBe("crosshair");
    model.handle(at("up", 60, 60, { snap, selection }));
    const linked = { kind: "system", id: 9, valid: false } as const;
    model.handle(at("down", 10, 10, { system: 7, shift: true, selection }));
    model.handle(at("move", 60, 60, { snap: linked, shift: true, selection }));
    model.handle(at("up", 60, 60, { snap: linked, shift: true, selection }));
    expect(intent.calls).toEqual([
      ["previewLane", { kind: "systems", ids: selection }, 60, 60, snap],
      ["connect", { kind: "systems", ids: selection }, snap],
      ["endLane"],
      ["previewLane", { kind: "systems", ids: selection }, 60, 60, linked],
      ["endLane"],
    ]);
  });

  it("reset mid-marquee or mid-group-move drops the preview and swallows the release", () => {
    const intent = selectRecorder();
    const model = new GestureModel(intent);
    model.handle(at("down", 10, 10, { shift: true }));
    model.handle(at("move", 30, 30, { shift: true }));
    model.reset();
    expect(model.busy()).toBe(false);
    model.handle(at("up", 30, 30, { shift: true }));
    const selection = [7, 8];
    model.handle(at("down", 10, 10, { system: 7, selection }));
    model.handle(at("move", 30, 30, { selection }));
    model.handle(at("cancel", 30, 30, { selection }));
    model.handle(at("up", 30, 30, { selection }));
    expect(intent.calls).toEqual([
      ["previewMarquee", 10, 10, 30, 30],
      ["endMarquee"],
      ["previewMoveGroup", selection, 20, 20],
      ["cancelMove"],
    ]);
  });
});

describe("GestureModel's double-click on a system", () => {
  /** A press and release in place on the system, the press at `time`. */
  function tap(model: MapModel, time: number, extra: Partial<MapInput> = {}) {
    const system = extra.system ?? 7;
    model.handle(at("down", 10, 10, { system, time, ...extra }));
    model.handle(at("up", 10, 10, { system, time: time + 60, ...extra }));
  }

  it("enters the system on a second click inside the window", () => {
    const intent = selectRecorder();
    const model = new GestureModel(intent);
    tap(model, 1000);
    tap(model, 1300);
    expect(intent.calls).toEqual([
      ["select", 7],
      ["enterSystem", 7],
    ]);
  });

  it("selects again, and enters nothing, when the second click comes after the window", () => {
    const intent = selectRecorder();
    const model = new GestureModel(intent);
    tap(model, 1000);
    tap(model, 1600);
    expect(intent.calls).toEqual([
      ["select", 7],
      ["select", 7],
    ]);
  });

  it("enters nothing when a drag comes between the two clicks", () => {
    const intent = selectRecorder();
    const model = new GestureModel(intent);
    tap(model, 1000);
    model.handle(at("down", 10, 10, { system: 7, time: 1100 }));
    model.handle(at("move", 40, 40, { time: 1150 }));
    model.handle(at("up", 40, 40, { time: 1200 }));
    tap(model, 1250);
    expect(intent.calls.filter(([name]) => name === "enterSystem")).toEqual([]);
  });

  it("enters nothing when the second click lands on a different system", () => {
    const intent = selectRecorder();
    const model = new GestureModel(intent);
    tap(model, 1000);
    tap(model, 1200, { system: 8 });
    expect(intent.calls).toEqual([
      ["select", 7],
      ["select", 8],
    ]);
  });

  it("enters nothing when the second click holds a modifier", () => {
    const intent = selectRecorder();
    const model = new GestureModel(intent);
    tap(model, 1000);
    tap(model, 1200, { ctrl: true });
    tap(model, 2000);
    tap(model, 2200, { shift: true });
    expect(intent.calls).toEqual([
      ["select", 7],
      ["toggleSelect", 7],
      ["select", 7],
      ["toggleSelect", 7],
    ]);
  });

  it("enters nothing when the second click is more than a few pixels from the first", () => {
    const intent = selectRecorder();
    const model = new GestureModel(intent);
    tap(model, 1000);
    model.handle(at("down", 30, 10, { system: 7, time: 1200 }));
    model.handle(at("up", 30, 10, { system: 7, time: 1250 }));
    expect(intent.calls).toEqual([
      ["select", 7],
      ["select", 7],
    ]);
  });
});
