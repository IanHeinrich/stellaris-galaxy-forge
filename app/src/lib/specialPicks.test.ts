import { describe, expect, it } from "vitest";
import {
  byId,
  clusterMember,
  clusterPick,
  detail,
  megastructureTypeView,
  pickSummary,
  placedNode,
} from "../test/builders";
import { PlacementGround } from "./placement/ground";
import { SpatialGrid } from "./spatialGrid";
import { SPAWN_BUFFER } from "../generated/constants";
import {
  previewArea,
  specialLinks,
  specialPlacement,
  specialSends,
  type NewSystems,
  type SpecialEntry,
} from "./specialPicks";

const RATLINGS: NewSystems = {
  places: [
    clusterMember("Home", { x: 0, y: 0, star_class: "sc_pulsar" }),
    clusterMember("Near", { x: 40, y: 0, refused: detail("Too close to Ostrava") }),
    clusterMember("Far", { x: 0, y: 60, star_class: "sc_k" }),
  ],
  lanes: [
    [0, 1],
    [0, 2],
  ],
};

function ground(...systems: ReturnType<typeof placedNode>[]): PlacementGround {
  const map = byId(...systems);
  const grid = new SpatialGrid();
  grid.build(map.values());
  return new PlacementGround(map, grid, { kind: "off" });
}

describe("a special system's preview", () => {
  it("draws the systems that fit with their lanes and links, and a refused one apart with none", () => {
    const preview = specialPlacement(RATLINGS, [
      [2, 7],
      [1, 8],
    ]);
    expect(preview.points).toEqual([
      { x: 0, y: 0 },
      { x: 0, y: 60 },
    ]);
    expect(preview.classes).toEqual(["sc_pulsar", "sc_k"]);
    expect(preview.pairs).toEqual([
      [-2, -1],
      [-2, 7],
    ]);
    expect(preview.outside).toEqual([{ x: 40, y: 0 }]);
  });

  it("draws one layout in the accent, its star not yet rolled", () => {
    const one = { places: [{ x: 5, y: 5, star_class: null, refused: null }], lanes: [] };
    expect(specialPlacement(one, [[0, 3]]).classes).toBeNull();
  });
});

describe("joining a special system to the galaxy", () => {
  it("lays lanes from the new systems to the existing ones near them, and none among themselves", () => {
    const links = specialLinks(
      RATLINGS,
      ground(placedNode(1, -30, 0), placedNode(2, 0, 90), placedNode(3, 900, 900)),
      1,
    );
    expect(links.length).toBeGreaterThan(0);
    expect(links.every(([index, system]) => index >= 0 && index < 3 && system > 0)).toBe(true);
    expect(links.map(([, system]) => system)).not.toContain(3);
  });

  it("lays none with no system in reach", () => {
    const one = { places: [{ x: 0, y: 0, star_class: null, refused: null }], lanes: [] };
    expect(specialLinks(one, ground(placedNode(3, 900, 900)), 1)).toEqual([]);
  });
});

describe("the area the picker keeps clear", () => {
  it("holds the preview's systems, the far ends of its links and the spawn ring, as the map shows them", () => {
    const one = { places: [{ x: 10, y: 0, star_class: null, refused: null }], lanes: [] };
    const preview = specialPlacement(one, [[0, 7]]);
    const systems = byId(placedNode(7, 40 + SPAWN_BUFFER, 5));
    const area = previewArea(preview, systems, { x: 0, y: 0 }, { x: 100, y: 100 }, { x: 2, y: -2 });
    expect(area).toEqual({
      left: 100 - 2 * SPAWN_BUFFER,
      top: 100 - 2 * SPAWN_BUFFER,
      right: 100 + 2 * (40 + SPAWN_BUFFER),
      bottom: 100 + 2 * SPAWN_BUFFER,
    });
  });

  it("is the right-clicked point where the map's scale is unknown", () => {
    expect(previewArea(null, new Map(), { x: 5, y: 5 }, { x: 30, y: 40 }, { x: 0, y: 0 })).toEqual({
      left: 30,
      top: 40,
      right: 30,
      bottom: 40,
    });
  });
});

describe("the ops placing a special system sends", () => {
  const RING = megastructureTypeView("ring_world_ruined", {
    placement: { place: "unsupported", why: { kind: "ring_world" } },
  });
  const types = new Map([[RING.key, RING]]);
  const summary = pickSummary({
    comes_with: [
      { kind: "anomaly", key: "CAT", name: "Anomaly" },
      { kind: "dig_site", key: "SITE", name: "Dig site" },
      { kind: "megastructure", key: "gateway_ruined", name: "Gateway" },
      { kind: "megastructure", key: RING.key, name: "Ring" },
    ],
    adds_event_targets: true,
  });
  const layout = { kind: "layout", pick: { layout: {}, summary } } as SpecialEntry;
  const cluster: SpecialEntry = { kind: "cluster", pick: clusterPick() };

  it("are a scenario's statements, several of them written at once, with any lanes", () => {
    const sent = (entry: SpecialEntry, joined: boolean) =>
      specialSends(entry, "script", { joined, extras: true, types });
    expect(sent(layout, false)).toEqual(["AddSystem"]);
    expect(sent(layout, true)).toEqual(["AddSystems", "AddLanePairs"]);
    expect(sent(cluster, true)).toEqual(["AddSystems", "AddLanePairs"]);
  });

  it("are a save's systems and lanes, what is planted when asked, and its event targets always", () => {
    const sent = (joined: boolean, extras: boolean) =>
      specialSends(layout, "built", { joined, extras, types });
    expect(sent(false, false)).toEqual(["AddSystemFromSpec", "AddEventTarget"]);
    expect(sent(true, true)).toEqual([
      "AddSystemFromSpec",
      "AddLanePairs",
      "AddAnomaly",
      "AddDigSite",
      "AddMegastructure",
      "AddRingWorld",
      "AddEventTarget",
    ]);
  });
});
