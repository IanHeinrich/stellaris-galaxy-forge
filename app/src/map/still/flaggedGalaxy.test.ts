import { expect, it } from "vitest";
import { placedNode } from "../../test/builders";
import { wholeGalaxy } from "./flaggedGalaxy";

const systems = [placedNode(1, -400, 0), placedNode(2, 500, 100), placedNode(3, 0, -300)];
const marked = [{ x: 500, y: 100 }];

it("fits every system in the picture, whatever its shape, and spots the ones marked", () => {
  const sample = wholeGalaxy({ systems, marked }, 380, 220);
  expect(sample).toEqual({
    systems,
    named: new Set(),
    planned: [],
    spots: marked,
    layers: ["systems"],
    over: { starTints: false },
    centre: { x: 50, y: -100 },
    scale: 0.4,
  });
  expect(wholeGalaxy({ systems, marked }, 200, 220).scale).toBe(0.2);
});

it("doesn't close in on a galaxy of one system", () => {
  const sample = wholeGalaxy({ systems: [systems[1]], marked: [] }, 380, 220);
  expect(sample.centre).toEqual({ x: 500, y: 100 });
  expect(sample.scale).toBe(1);
});
