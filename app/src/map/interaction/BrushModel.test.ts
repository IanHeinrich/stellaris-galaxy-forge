import { describe, expect, it } from "vitest";
import { at } from "../../test/mapIntent";
import { brushRecorder } from "./gestureFixture";
import { BrushModel } from "./BrushModel";

describe("BrushModel", () => {
  it("lays one stroke from press to release and commits it once", () => {
    const intent = brushRecorder();
    const model = new BrushModel("paint", intent);
    model.handle(at("move", 5, 5));
    model.handle(at("down", 10, 10));
    expect(model.busy()).toBe(true);
    model.handle(at("move", 30, 30));
    model.handle(at("move", 40, 45));
    model.handle(at("up", 40, 45));
    expect(model.busy()).toBe(false);
    expect(model.cursor()).toBe("crosshair");
    expect(intent.calls).toEqual([
      ["hoverBrush", "paint", 5, 5, false],
      ["beginStroke", "paint", 10, 10, false],
      ["extendStroke", 30, 30],
      ["extendStroke", 40, 45],
      ["commitStroke"],
      ["hoverBrush", "paint", 40, 45, false],
    ]);
  });

  it("a cancelled stroke, or one Esc drops, commits nothing", () => {
    const intent = brushRecorder();
    const model = new BrushModel("erase", intent);
    model.handle(at("down", 10, 10));
    model.handle(at("move", 30, 30));
    model.handle(at("cancel", 30, 30));
    model.handle(at("down", 10, 10));
    model.reset();
    model.handle(at("up", 10, 10));
    expect(intent.calls).toEqual([
      ["beginStroke", "erase", 10, 10, false],
      ["extendStroke", 30, 30],
      ["cancelStroke"],
      ["endBrush"],
      ["beginStroke", "erase", 10, 10, false],
      ["cancelStroke"],
      ["endBrush"],
    ]);
  });

  it("Alt held at the press inverts the stroke, and the circle shows it", () => {
    const intent = brushRecorder();
    new BrushModel("paint", intent).handle(at("down", 10, 10, { alt: true }));
    new BrushModel("erase", intent).handle(at("down", 10, 10, { alt: true }));
    new BrushModel("erase", intent).handle(at("move", 12, 12, { alt: true }));
    expect(intent.calls).toEqual([
      ["beginStroke", "erase", 10, 10, false],
      ["beginStroke", "paint", 10, 10, false],
      ["hoverBrush", "paint", 12, 12, false],
    ]);
  });

  it("the lane brushes stroke as the others do, and Alt turns Connect and Cut into each other", () => {
    const intent = brushRecorder();
    const connect = new BrushModel("connect", intent);
    connect.handle(at("down", 10, 10));
    connect.handle(at("up", 10, 10));
    new BrushModel("connect", intent).handle(at("down", 10, 10, { alt: true }));
    new BrushModel("cut", intent).handle(at("down", 10, 10, { alt: true }));
    new BrushModel("cut", intent).handle(at("move", 12, 12));
    new BrushModel("cut", intent).handle(at("move", 12, 12, { alt: true }));
    expect(intent.calls).toEqual([
      ["beginStroke", "connect", 10, 10, false],
      ["commitStroke"],
      ["hoverBrush", "connect", 10, 10, false],
      ["beginStroke", "cut", 10, 10, false],
      ["beginStroke", "connect", 10, 10, false],
      ["hoverBrush", "cut", 12, 12, false],
      ["hoverBrush", "connect", 12, 12, false],
    ]);
  });

  it("Alt on Erase follows its target: systems paint, and lanes only connect", () => {
    const intent = brushRecorder();
    let target: "systems" | "lanes" = "lanes";
    const erase = new BrushModel("erase", intent, () => target);
    erase.handle(at("move", 12, 12, { alt: true }));
    erase.handle(at("down", 10, 10, { alt: true }));
    erase.handle(at("up", 10, 10, { alt: true }));
    target = "systems";
    erase.handle(at("down", 10, 10, { alt: true }));
    expect(intent.calls).toEqual([
      ["hoverBrush", "connect", 12, 12, false],
      ["beginStroke", "connect", 10, 10, false],
      ["commitStroke"],
      ["hoverBrush", "connect", 10, 10, false],
      ["beginStroke", "paint", 10, 10, false],
    ]);
  });

  it("Alt flips the height brush, which has no inverse brush to turn into", () => {
    const intent = brushRecorder();
    const height = new BrushModel("height", intent);
    height.handle(at("move", 12, 12, { alt: true }));
    height.handle(at("down", 10, 10, { alt: true }));
    height.handle(at("up", 10, 10));
    expect(intent.calls).toEqual([
      ["hoverBrush", "height", 12, 12, true],
      ["beginStroke", "height", 10, 10, true],
      ["commitStroke"],
      ["hoverBrush", "height", 10, 10, false],
    ]);
  });
});
