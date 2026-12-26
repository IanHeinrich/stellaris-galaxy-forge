import { describe, expect, it } from "vitest";
import { at } from "../../test/mapIntent";
import {
  CENTRE,
  click,
  HANDLE_X,
  HANDLE_Y,
  LANE,
  LANE_EDGE,
  RING,
  selectRecorder,
} from "./gestureFixture";
import { GestureModel } from "./GestureModel";
import type { MapInput } from "./MapIntent";

describe("GestureModel on a nebula", () => {
  it("a click on the ring or the centre selects it, and one inside it selects nothing", () => {
    const intent = selectRecorder();
    const model = new GestureModel(intent);
    click(model, { nebula: RING });
    click(model, { nebula: CENTRE });
    click(model, {});
    expect(intent.calls).toEqual([["selectNebula", 3], ["selectNebula", 3], ["clearSelection"]]);
  });

  it("a system or a lane under the pointer wins over the nebula", () => {
    const intent = selectRecorder();
    const model = new GestureModel(intent);
    click(model, { system: 7, nebula: RING });
    click(model, { edge: LANE_EDGE, nebula: RING });
    expect(intent.calls).toEqual([
      ["select", 7],
      ["selectLane", LANE],
    ]);
  });

  it("a drag on the ring moves it, previewing each point and committing the last", () => {
    const intent = selectRecorder();
    const model = new GestureModel(intent);
    model.handle(at("down", 10, 10, { nebula: RING }));
    model.handle(at("move", 30, 30));
    expect(model.busy()).toBe(true);
    expect(model.cursor()).toBe("grabbing");
    model.handle(at("move", 40, 45));
    model.handle(at("up", 40, 45));
    expect(intent.calls).toEqual([
      ["previewNebula", 3, 30, 30],
      ["previewNebula", 3, 40, 45],
      ["commitNebula", 3, 40, 45],
    ]);
  });

  it("a drag on a handle previews the radius at each point and commits the last", () => {
    const intent = selectRecorder();
    const model = new GestureModel(intent);
    model.handle(at("down", 10, 10, { nebula: HANDLE_X }));
    model.handle(at("move", 30, 30));
    expect(model.cursor()).toBe("grabbing");
    model.handle(at("move", 60, 20));
    model.handle(at("up", 60, 20));
    expect(intent.calls).toEqual([
      ["previewNebulaRadius", 3, 30, 30],
      ["previewNebulaRadius", 3, 60, 20],
      ["commitNebulaRadius", 3, 60, 20],
    ]);
  });

  it("a drag from the centre moves the nebula as the ring does, and a click there selects it", () => {
    const intent = selectRecorder();
    const model = new GestureModel(intent);
    model.handle(at("down", 10, 10, { nebula: CENTRE }));
    model.handle(at("move", 30, 30));
    expect(model.cursor()).toBe("grabbing");
    model.handle(at("up", 60, 20));
    click(model, { nebula: CENTRE });
    expect(intent.calls).toEqual([
      ["previewNebula", 3, 30, 30],
      ["commitNebula", 3, 60, 20],
      ["selectNebula", 3],
    ]);
  });

  it("idle cursor says move on the ring and the centre, and a resize arrow along the handle's axis", () => {
    const intent = selectRecorder();
    const model = new GestureModel(intent);
    const cursorAt = (extra: Partial<MapInput>) => {
      model.handle(at("move", 5, 5, extra));
      return model.cursor();
    };
    expect(cursorAt({ nebula: RING })).toBe("move");
    expect(cursorAt({ nebula: HANDLE_X })).toBe("ew-resize");
    expect(cursorAt({ nebula: HANDLE_Y })).toBe("ns-resize");
    expect(cursorAt({ nebula: CENTRE })).toBe("move");
  });

  it("reset mid-drag drops the ghost ring and commits nothing", () => {
    const intent = selectRecorder();
    const model = new GestureModel(intent);
    model.handle(at("down", 10, 10, { nebula: RING }));
    model.handle(at("move", 30, 30));
    model.reset();
    expect(model.busy()).toBe(false);
    model.handle(at("up", 30, 30));
    model.handle(at("down", 10, 10, { nebula: HANDLE_Y }));
    model.handle(at("move", 30, 30));
    model.handle(at("cancel", 30, 30));
    model.handle(at("up", 30, 30));
    expect(intent.calls).toEqual([
      ["previewNebula", 3, 30, 30],
      ["endNebula"],
      ["previewNebulaRadius", 3, 30, 30],
      ["endNebula"],
    ]);
  });

  it("right-click on a nebula targets it, and on empty space keeps the space target", () => {
    const intent = selectRecorder();
    const model = new GestureModel(intent);
    for (const extra of [{ nebula: RING }, {}]) {
      model.handle(at("down", 10, 20, { ...extra, button: 2 }));
      model.handle(at("up", 10, 20, { ...extra, button: 2 }));
    }
    expect(intent.calls).toEqual([
      ["contextMenu", { kind: "nebula", index: 3 }, 10, 20],
      ["contextMenu", { kind: "space", x: 10, y: 20 }, 10, 20],
    ]);
  });

  it("shift-drag over a nebula still draws a marquee", () => {
    const intent = selectRecorder();
    const model = new GestureModel(intent);
    model.handle(at("down", 10, 10, { nebula: RING, shift: true }));
    model.handle(at("move", 40, 40, { shift: true }));
    model.handle(at("up", 40, 40, { shift: true }));
    expect(intent.calls).toEqual([
      ["previewMarquee", 10, 10, 40, 40],
      ["selectInRect", 10, 10, 40, 40, "replace"],
      ["endMarquee"],
    ]);
  });
});
