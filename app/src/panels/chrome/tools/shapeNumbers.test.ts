import { expect, it } from "vitest";
import { SHAPE_SPECS } from "../../../lib/shapes/specs";
import { numberIn } from "./shapeNumbers";

it("reads a field only from a shape that has it", () => {
  expect(numberIn<"polygon">({ ...SHAPE_SPECS.polygon.initial, sides: 7 }, "sides")).toBe(7);
  // @ts-expect-error a circle has no sides
  expect(numberIn<"circle">(SHAPE_SPECS.circle.initial, "sides")).toBeUndefined();
  // @ts-expect-error a rectangle's centre is a point, not a number
  expect(numberIn<"rect">(SHAPE_SPECS.rect.initial, "centre")).toEqual({ x: 0, y: 0 });
});
