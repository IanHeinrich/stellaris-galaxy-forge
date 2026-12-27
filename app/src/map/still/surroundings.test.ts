import { expect, it } from "vitest";
import { SpatialGrid } from "../../lib/spatialGrid";
import { byId, lanesTo, name, placedNode } from "../../test/builders";
import { surroundings } from "./surroundings";

const systems = byId(
  { ...placedNode(1, 20, 0), lanes: lanesTo(3) },
  placedNode(2, 0, 30),
  { ...placedNode(3, 5000, 0), lanes: lanesTo(1) },
  placedNode(4, 0, 5000),
);
const grid = new SpatialGrid();
grid.build(systems.values());
const at = { x: 0, y: 0 };
const added = { ...placedNode(9, 0, 0), name: name("New Star") };

it("stands the nearest system 50 pixels off, with the systems in reach and at their lanes' ends", () => {
  const sample = surroundings({ at, added: [added], systems, grid, planned: [] }, 150, 140);
  expect(sample.scale).toBe(2.5);
  expect(sample.centre).toEqual(at);
  expect(sample.systems.map((s) => s.id).sort()).toEqual([1, 2, 3, 9]);
  expect(sample.named).toEqual(new Set([9]));
  expect(sample.marked).toEqual([at]);
});

it("keeps every system of a cluster in view and marks each, and names none", () => {
  const cluster = [added, placedNode(10, 90, 0), placedNode(11, 0, 160)];
  const sample = surroundings({ at, added: cluster, systems, grid, planned: [] }, 150, 140);
  expect(sample.centre).toEqual({ x: 45, y: 80 });
  expect(sample.scale).toBe(0.5);
  expect(sample.named.size).toBe(0);
  expect(sample.marked).toEqual([at, { x: 90, y: 0 }, { x: 0, y: 160 }]);
});

it("shows and marks the point before a system is rolled there", () => {
  const sample = surroundings({ at, added: [], systems, grid, planned: [] }, 150, 140);
  expect(sample.centre).toEqual(at);
  expect(sample.systems.map((s) => s.id)).not.toContain(9);
  expect(sample.marked).toEqual([at]);
});
