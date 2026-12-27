import { describe, expect, it } from "vitest";
import type { FleetSummary } from "../../generated/FleetSummary";
import type { PlanetSummary } from "../../generated/PlanetSummary";
import type { ShipSizeView } from "../../generated/ShipSizeView";
import { fleetSummary, planetSummary, shipSizeView } from "../../test/builders";
import { fleetGlyph, fleetIcon, fleetIconKeys, formatPops, orderedPlanets } from "./rows";

const planet = (p: Partial<PlanetSummary> & { id: number }): PlanetSummary =>
  planetSummary({ class: "pc_barren", habitable: false, ...p });

const fleet = (sizes: Array<[string, number]>): FleetSummary =>
  fleetSummary({ ships: 0, ship_sizes: sizes.map(([key, count]) => ({ key, count })) });

const SHIP_SIZES = new Map<string, ShipSizeView>(
  [
    shipSizeView("corvette", { icon: "ship_size_military_1", role: "military" }),
    shipSizeView("cruiser", { icon: "ship_size_military_8", role: "military" }),
    shipSizeView("battleship", { icon: "ship_size_military_16", role: "military" }),
    shipSizeView("constructor", { icon: "ship_size_constructor", role: "constructor" }),
    shipSizeView("mining_station", { role: "mining_station" }),
    shipSizeView("research_station", { role: "research_station" }),
    shipSizeView("starbase_outpost", {
      icon: "ship_size_military_station",
      icon_frame: 1,
      role: "starbase",
    }),
    shipSizeView("starbase_citadel", {
      icon: "ship_size_military_station",
      icon_frame: 5,
      role: "starbase",
    }),
    shipSizeView("juggernaut", { icon: "ship_size_military_64", icon_frame: 7 }),
    shipSizeView("civilian_arkship_tier_1", {
      icon: "ship_size_civilian_arkship_tier_1",
      icon_frame: 16,
    }),
    shipSizeView("ghost_ship", { icon_frame: 2, role: "science" }),
    shipSizeView("unknown_hull"),
  ].map((size) => [size.key, size]),
);

describe("formatPops", () => {
  it("writes pop counts as the game does", () => {
    expect(formatPops(0)).toBe("0");
    expect(formatPops(834)).toBe("834");
    expect(formatPops(5432)).toBe("5.4K");
    expect(formatPops(1_250_000)).toBe("1.3M");
  });
});

describe("orderedPlanets", () => {
  const isStar = (p: PlanetSummary) => p.class === "star" || p.class.endsWith("_star");

  it("puts the capital first, then colonies, then free habitable worlds, each with its moons", () => {
    const planets = [
      planet({ id: 1, class: "pc_gas_giant" }),
      planet({ id: 2, class: "pc_barren", moon: true }),
      planet({ id: 3, class: "pc_continental", habitable: true }),
      planet({ id: 4, class: "pc_arid", colonised: true, capital: true }),
      planet({ id: 5, class: "pc_barren", moon: true }),
      planet({ id: 6, class: "pc_desert", colonised: true }),
    ];
    expect(orderedPlanets(planets, isStar).map((p) => p.id)).toEqual([4, 5, 6, 3, 1, 2]);
  });

  it("puts the star before the capital, wherever the file writes it", () => {
    const save = [
      planet({ id: 1, class: "pc_arid", colonised: true, capital: true }),
      planet({ id: 2, class: "pc_barren", moon: true }),
      planet({ id: 3, class: "pc_g_star" }),
    ];
    expect(orderedPlanets(save, isStar).map((p) => p.id)).toEqual([3, 1, 2]);

    const scenario = [
      planet({ id: 1, class: "pc_continental", habitable: true }),
      planet({ id: 2, class: "star" }),
    ];
    expect(orderedPlanets(scenario, isStar).map((p) => p.id)).toEqual([2, 1]);
  });
});

describe("fleetIcon", () => {
  it("takes the highest military rank present, else the first size's icon", () => {
    expect(
      fleetIcon(
        fleet([
          ["corvette", 4],
          ["battleship", 1],
          ["cruiser", 2],
        ]),
        SHIP_SIZES,
      ),
    ).toBe("ship_size_military_16");
    expect(fleetIcon(fleet([["constructor", 1]]), SHIP_SIZES)).toBe("ship_size_constructor");
    expect(fleetIcon(fleet([["unknown_hull", 1]]), SHIP_SIZES)).toBeNull();
    expect(fleetIcon(fleet([]), SHIP_SIZES)).toBeNull();
  });
});

describe("fleetIconKeys", () => {
  const keys = (size: string) => fleetIconKeys(fleet([[size, 1]]), SHIP_SIZES);

  it("shows a station's resource and a starbase's level in the game's art", () => {
    expect(keys("mining_station")).toEqual(["sprite:GFX_resource_minerals"]);
    expect(keys("research_station")).toEqual(["sprite:GFX_research_icon"]);
    expect(keys("starbase_outpost")).toEqual([
      "sprite:GFX_starbase_ship_size_small#1",
      "sprite:GFX_starbase_outliner#1",
      "sprite:GFX_ship_size_military_station",
    ]);
    expect(keys("starbase_citadel")).toEqual([
      "sprite:GFX_starbase_ship_size_small#5",
      "sprite:GFX_starbase_outliner#5",
      "sprite:GFX_ship_size_military_station",
    ]);
  });

  it("shows the resource a station works first, then the station's own icon", () => {
    const station = (size: string, works: string[]) =>
      fleetSummary({ ships: 1, ship_sizes: [{ key: size, count: 1 }], works });
    expect(fleetIconKeys(station("mining_station", ["energy"]), SHIP_SIZES)).toEqual([
      "sprite:GFX_resource_energy",
      "sprite:GFX_resource_minerals",
    ]);
    expect(
      fleetIconKeys(
        station("research_station", ["engineering", "physics"]),
        SHIP_SIZES,
        new Map([["engineering_research", "sprite:GFX_resource_engineering_alt"]]),
      ),
    ).toEqual(["sprite:GFX_resource_engineering_alt", "sprite:GFX_research_icon"]);
    expect(fleetIconKeys(station("research_station", []), SHIP_SIZES)).toEqual([
      "sprite:GFX_research_icon",
    ]);
  });

  it("keeps every other ship's own ship-size icon, and nothing for a size without one", () => {
    expect(keys("constructor")).toEqual(["sprite:GFX_ship_size_constructor"]);
    expect(keys("juggernaut")).toEqual(["sprite:GFX_ship_size_military_64"]);
    expect(keys("civilian_arkship_tier_1")).toEqual([
      "sprite:GFX_ship_size_civilian_arkship_tier_1",
    ]);
    expect(keys("ghost_ship")).toEqual([]);
    expect(
      fleetIconKeys(
        fleet([
          ["corvette", 3],
          ["cruiser", 1],
        ]),
        SHIP_SIZES,
      ),
    ).toEqual(["sprite:GFX_ship_size_military_8"]);
    expect(keys("unknown_hull")).toEqual([]);
    expect(keys("modded_mining_station")).toEqual([]);
  });
});

describe("fleetGlyph", () => {
  const glyph = (size: string) => fleetGlyph(fleet([[size, 1]]), SHIP_SIZES);

  it("stands for what the hull whose icon is shown is for, and a star for any other", () => {
    expect(glyph("corvette")).toBe("⋀");
    expect(glyph("constructor")).toBe("🔧");
    expect(glyph("mining_station")).toBe("✶");
    expect(glyph("unknown_hull")).toBe("✶");
    expect(glyph("not_in_the_data")).toBe("✶");
  });
});
