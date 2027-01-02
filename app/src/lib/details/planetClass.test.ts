import { describe, expect, it } from "vitest";
import type { PlanetClassView } from "../../generated/PlanetClassView";
import { planetClassView } from "../../test/builders";
import {
  CLASS_FIXED,
  CLASSES_NEED_GAME_DATA,
  COLONY_CLASS_FIXED,
  classFieldReason,
  classLossWarnings,
  classRows,
} from "./planetClass";

const CLASSES = new Map<string, PlanetClassView>(
  [
    planetClassView("pc_continental", false, null, { change: "any", models: 4 }),
    planetClassView("pc_ocean", false, null, { change: "any", models: 3 }),
    planetClassView("pc_barren", false, null, { habitable: false, models: 3 }),
    planetClassView("pc_city", false, null, { models: 1, moonless: true }),
    planetClassView("pc_habitat", false, null, {
      change: { structure: { district_set: "habitat", model: "orbital_habitat" } },
      becomes: ["pc_lathe", "pc_crystal"],
    }),
    planetClassView("pc_crystal", false, null, {
      change: { structure: { district_set: "habitat", model: "orbital_habitat" } },
      becomes: ["pc_habitat", "pc_lathe"],
    }),
    planetClassView("pc_lathe", false, null, {
      change: { structure: { district_set: "lathe", model: "orbital_habitat" } },
      becomes: ["pc_crystal", "pc_habitat"],
    }),
    planetClassView("pc_ark", false, null, {
      change: { structure: { district_set: "ark", model: "ark" } },
    }),
    planetClassView("pc_look", false, null, { change: "any", look_only: true }),
    planetClassView("pc_orbital_site", false, null, { hidden_model: true }),
    planetClassView("pc_g_star"),
  ].map((c) => [c.key, c]),
);

const label = (key: string) => key.replace("pc_", "");

describe("the classes a planet may take", () => {
  it("offers an uncolonised planet every class that changes, habitable first", () => {
    expect(classRows("pc_barren", false, false, CLASSES, label)).toEqual([
      { key: "pc_city", label: "city", group: "Habitable" },
      { key: "pc_continental", label: "continental", group: "Habitable" },
      { key: "pc_ocean", label: "ocean", group: "Habitable" },
    ]);
  });

  it("never offers a class mods only use as a look, or one whose model draws nothing", () => {
    const keys = classRows("pc_barren", false, false, CLASSES, label).map((r) => r.key);
    expect(keys).not.toContain("pc_look");
    expect(keys).not.toContain("pc_orbital_site");
    expect(classRows("pc_orbital_site", false, false, CLASSES, label).map((r) => r.key)).toEqual([
      "pc_city",
      "pc_continental",
      "pc_ocean",
      "pc_barren",
    ]);
  });

  it("leaves a moon out the classes that cannot be moons", () => {
    expect(classRows("pc_barren", false, true, CLASSES, label).map((r) => r.key)).toEqual([
      "pc_continental",
      "pc_ocean",
    ]);
  });

  it("offers a built world, colony or not, only the built worlds its class names", () => {
    for (const colonised of [false, true]) {
      expect(classRows("pc_habitat", colonised, true, CLASSES, label)).toEqual([
        { key: "pc_crystal", label: "crystal", group: "Habitable" },
        { key: "pc_lathe", label: "lathe", group: "Habitable" },
      ]);
    }
    const others = classRows("pc_barren", false, false, CLASSES, label).map((r) => r.key);
    expect(others).not.toContain("pc_habitat");
  });

  it("says why a planet keeps its class", () => {
    expect(classFieldReason("pc_ark", true, CLASSES)).toBe(CLASS_FIXED);
    expect(classFieldReason("pc_city", true, CLASSES)).toBe(COLONY_CLASS_FIXED);
    expect(classFieldReason("pc_barren", false, new Map())).toBe(CLASSES_NEED_GAME_DATA);
    expect(classFieldReason("pc_barren", false, CLASSES)).toBeNull();
  });
});

describe("what a class change takes from a colony", () => {
  const rows = classRows("pc_habitat", true, false, CLASSES, label);
  const warnings = (districts: number, every_district: boolean, buildings: number) =>
    classLossWarnings(rows, [
      { class: "pc_lathe", lost: { districts, every_district, buildings } },
    ]);

  it("counts the districts and buildings, and says when every district goes", () => {
    expect(warnings(15, false, 2)).toEqual([
      "Changing the class to lathe removes 15 districts and 2 buildings.",
    ]);
    expect(warnings(7, true, 1)).toEqual([
      "Changing the class to lathe removes all 7 districts and 1 building.",
    ]);
    expect(warnings(1, true, 0)).toEqual([
      "Changing the class to lathe removes the only district.",
    ]);
  });

  it("says nothing of a class the field doesn't offer, or when nothing goes", () => {
    const lost = { districts: 1, every_district: false, buildings: 0 };
    expect(classLossWarnings(rows, [{ class: "pc_ark", lost }])).toEqual([]);
    expect(classLossWarnings(rows, [])).toEqual([]);
  });
});
