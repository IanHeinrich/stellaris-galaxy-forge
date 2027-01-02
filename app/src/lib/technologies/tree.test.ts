import { describe, expect, it } from "vitest";
import { technologyRows } from "./technologies";
import { research, standing, technology } from "./technologyFixture";
import {
  atStart,
  CARD,
  centred,
  chainOf,
  fitted,
  held,
  laneInSight,
  technologyTree,
  wayTo,
  ZOOM,
  zoomed,
} from "./tree";

const ALL = [
  technology("a", { tier: 1 }),
  technology("b", { tier: 1, requires: [["a"]] }),
  technology("c", { tier: 2, requires: [["a"], ["p"]] }),
  technology("d", { tier: 2, requires: [["b", "c"]] }),
  technology("alone", { tier: 1 }),
  technology("other", { tier: 1, category: "Materials" }),
  technology("p", { area: "physics" }),
];
const rows = new Map(technologyRows(ALL, null).map((row) => [row.def.key, row]));
const tree = technologyTree("engineering", rows);
const at = (key: string) => tree.nodes.get(key) ?? { x: NaN, y: NaN };

describe("the tree of an area", () => {
  it("has each technology of the area, right of all it needs and over no other", () => {
    expect([...tree.nodes.keys()].sort()).toEqual(["a", "alone", "b", "c", "d", "other"]);
    for (const { from, to } of tree.links) expect(at(from).x).toBeLessThan(at(to).x);
    const places = [...tree.nodes.values()].map(({ x, y }) => `${x},${y}`);
    expect(new Set(places).size).toBe(places.length);
  });

  it("draws a line for each need, and names one of another area on the card", () => {
    expect(tree.links.map(({ from, to }) => `${from}>${to}`).sort()).toEqual([
      "a>b",
      "a>c",
      "b>d",
      "c>d",
    ]);
    expect(tree.nodes.get("c")?.elsewhere.map(({ def }) => def.key)).toEqual(["p"]);
  });

  it("hangs each from one it needs, along rows that are free up to its card", () => {
    const main = tree.links.filter((link) => link.main);
    expect(main.map(({ to }) => to).sort()).toEqual(["b", "c", "d"]);
    for (const { from, to } of main) {
      const between = [...tree.nodes.values()].filter(
        ({ x, y }) => y === at(to).y && x > at(from).x && x < at(to).x,
      );
      expect(between).toEqual([]);
    }
  });

  it("keeps each category apart, and each tier to its own columns", () => {
    const [materials, voidcraft] = tree.categories;
    expect([materials.name, voidcraft.name]).toEqual(["Materials", "Voidcraft"]);
    expect(at("other").y + CARD.height).toBeLessThan(voidcraft.top);
    expect(tree.tiers.map(({ tier }) => tier)).toEqual([1, 2]);
    expect(at("d").x).toBeGreaterThanOrEqual(tree.tiers[1].left);
    expect(at("b").x + CARD.width).toBeLessThan(tree.tiers[1].left);
  });

  it("draws technologies that need each other", () => {
    const loop = [technology("x", { requires: [["y"]] }), technology("y", { requires: [["x"]] })];
    const both = new Map(technologyRows(loop, null).map((row) => [row.def.key, row]));
    expect(technologyTree("engineering", both).nodes.size).toBe(2);
  });
});

describe("the way to a technology", () => {
  it("is what its standing names, by place in the game's order and not the list's", () => {
    const catalogue = [technology("z", { name: "Zeta" }), technology("a", { name: "Alpha" })];
    const standings = [standing({}), standing({ needs: [0] })];
    const sorted = technologyRows(catalogue, { ...research(), standings });
    expect(sorted.map(({ def }) => def.key)).toEqual(["a", "z"]);
    expect([...wayTo("a", sorted)].sort()).toEqual(["a", "z"]);
    expect([...wayTo("z", sorted)]).toEqual(["z"]);
  });
});

describe("the chain of a technology", () => {
  const chain = (key: string, way: string[] = []) => {
    const { before, after } = chainOf(key, rows, new Set(way));
    return [[...before].sort(), [...after].sort()];
  };

  it("is all it is built on, and what it leads to", () => {
    expect(chain("b")).toEqual([["a"], ["d"]]);
    expect(chain("c")).toEqual([["a", "p"], ["d"]]);
    expect(chain("alone")).toEqual([[], []]);
  });

  it("goes by what is to be researched where either of two will do", () => {
    expect(chain("d")).toEqual([["a", "b", "c", "p"], []]);
    expect(chain("d", ["b"])).toEqual([["a", "b"], []]);
  });
});

describe("moving about the tree", () => {
  const pane = { width: 800, height: 600 };

  it("zooms about the pointer", () => {
    const view = zoomed({ x: 10, y: 20, zoom: 0.5 }, 2, 110, 220);
    expect(view).toEqual({ x: -90, y: -180, zoom: 1 });
  });

  it("fits the whole tree, and puts a card in the middle at a size to read", () => {
    const all = fitted({ width: 8000, height: 3000 }, pane);
    expect(all.zoom).toBeCloseTo(0.1);
    const card = centred({ x: 1000, y: 1000 }, pane, all.zoom);
    expect(card.zoom).toBeGreaterThan(0.8);
    expect(card.x + (1000 + CARD.width / 2) * card.zoom).toBeCloseTo(400);
  });

  it("opens at the start at a size to read, or whole where it fits", () => {
    expect(atStart({ width: 8000, height: 3000 }, pane)).toEqual({
      x: 0,
      y: 0,
      zoom: ZOOM.readable,
    });
    expect(atStart({ width: 400, height: 300 }, pane).x).toBe(200);
  });

  it("names a category beside what is in sight of it", () => {
    const lane = { name: "Voidcraft", icon: null, top: 100, height: 1000 };
    const at = (y: number) => laneInSight(lane, { x: 0, y, zoom: 1 }, pane);
    expect(at(0)).toEqual({ top: 100, height: 500 });
    expect(at(-600)).toEqual({ top: 32, height: 468 });
    expect(at(-1100)).toBeNull();
  });

  it("never loses the tree off the side of the pane", () => {
    const size = { width: 1000, height: 1000 };
    const view = held({ x: 5000, y: -5000, zoom: 1 }, size, pane);
    expect(view).toEqual({ x: 720, y: -920, zoom: 1 });
  });
});
