import { describe, expect, it } from "vitest";
import { at } from "../../test/mapIntent";
import { shapeRecorder } from "./gestureFixture";
import { ShapeModel } from "./ShapeModel";

const SNAP = { snap: true, constrain: false };

describe("ShapeModel", () => {
  it("a press away from the shape draws a new one from the press point, and the release ends it", () => {
    const intent = shapeRecorder();
    const model = new ShapeModel(intent);
    model.handle(at("move", 5, 5));
    expect(model.cursor()).toBe("crosshair");
    model.handle(at("down", 10, 10));
    expect(model.busy()).toBe(true);
    model.handle(at("move", 30, 30));
    model.handle(at("move", 40, 45, { shift: true }));
    model.handle(at("up", 40, 45));
    expect(model.busy()).toBe(false);
    const draw = { kind: "draw", anchor: { x: 10, y: 10 } };
    expect(intent.calls).toEqual([
      ["shapeDrag", draw, 30, 30, SNAP],
      ["shapeDrag", draw, 40, 45, { snap: true, constrain: true }],
      ["endShapeDrag", false],
    ]);
  });

  it("a press on a handle drags that handle, and one inside moves the shape from the press", () => {
    const intent = shapeRecorder();
    const handle = new ShapeModel(intent);
    handle.handle(at("move", 10, 10, { shape: { kind: "handle", id: "rim" } }));
    expect(handle.cursor()).toBe("grab");
    handle.handle(at("down", 10, 10, { shape: { kind: "handle", id: "rim" } }));
    handle.handle(at("move", 20, 10));
    expect(handle.cursor()).toBe("grabbing");
    const inside = new ShapeModel(intent);
    inside.handle(at("move", 50, 50, { shape: { kind: "inside" } }));
    expect(inside.cursor()).toBe("move");
    inside.handle(at("down", 50, 50, { shape: { kind: "inside" } }));
    inside.handle(at("move", 60, 70));
    expect(intent.calls).toEqual([
      ["shapeDrag", { kind: "handle", id: "rim" }, 20, 10, SNAP],
      ["shapeDrag", { kind: "move", press: { x: 50, y: 50 } }, 60, 70, SNAP],
    ]);
  });

  it("Alt at the press draws a shape to erase inside, where systems can be erased, even on a handle", () => {
    const intent = shapeRecorder();
    const erasing = new ShapeModel(intent, () => true);
    erasing.handle(at("down", 10, 10, { alt: true, shape: { kind: "handle", id: "rim" } }));
    erasing.handle(at("move", 30, 30));
    erasing.handle(at("up", 30, 30));
    const keeping = new ShapeModel(intent, () => false);
    keeping.handle(at("down", 10, 10, { alt: true }));
    keeping.handle(at("move", 30, 30));
    expect(intent.calls).toEqual([
      ["shapeDrag", { kind: "erase", anchor: { x: 10, y: 10 } }, 30, 30, SNAP],
      ["endShapeDrag", false],
      ["shapeDrag", { kind: "draw", anchor: { x: 10, y: 10 } }, 30, 30, SNAP],
    ]);
  });

  it("Ctrl at the press turns snapping off for the whole drag", () => {
    const intent = shapeRecorder();
    const model = new ShapeModel(intent);
    model.handle(at("down", 10, 10, { ctrl: true }));
    model.handle(at("move", 30, 30));
    model.handle(at("move", 40, 40, { ctrl: true }));
    expect(intent.calls.map((c) => c[4])).toEqual([
      { snap: false, constrain: false },
      { snap: false, constrain: false },
    ]);
  });

  it("a click that never passes the drag threshold leaves the shape alone", () => {
    const intent = shapeRecorder();
    const model = new ShapeModel(intent);
    model.handle(at("down", 10, 10));
    model.handle(at("move", 11, 11));
    model.handle(at("up", 11, 11));
    model.handle(at("down", 50, 50, { shape: { kind: "inside" } }));
    model.reset();
    expect(intent.calls).toEqual([]);
  });

  it("Esc or a cancelled pointer mid-drag puts back the shape the drag started from", () => {
    const intent = shapeRecorder();
    const model = new ShapeModel(intent);
    model.handle(at("down", 10, 10));
    model.handle(at("move", 30, 30));
    model.reset();
    expect(model.busy()).toBe(false);
    model.handle(at("up", 30, 30));
    model.handle(at("down", 10, 10, { shape: { kind: "inside" } }));
    model.handle(at("move", 30, 30));
    model.handle(at("cancel", 30, 30));
    expect(intent.calls.map((c) => c[0] === "endShapeDrag" && c)).toEqual([
      false,
      ["endShapeDrag", true],
      false,
      ["endShapeDrag", true],
    ]);
  });
});
