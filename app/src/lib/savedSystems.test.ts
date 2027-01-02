import { describe, expect, it } from "vitest";

import type { MissingContent } from "../generated/MissingContent";
import type { MissingKind } from "../generated/MissingKind";
import { planetClassView, planetSummary, savedSystem, systemDetails } from "../test/builders";
import {
  exportName,
  keptMoons,
  keptPlanets,
  leftText,
  missingLines,
  namedAlready,
} from "./savedSystems";

const lacks = (kind: MissingKind, source: string | null = null, key: string = kind) =>
  ({ kind, key, source }) satisfies MissingContent;

describe("what a saved system needs", () => {
  it("names each mod once, then says what the player will see, a sentence for each kind", () => {
    expect(
      missingLines([
        lacks("star_class", "Giga"),
        lacks("planet_class", "Giga", "pc_a"),
        lacks("planet_class", "Giga", "pc_b"),
        lacks("deposit"),
      ]),
    ).toEqual([
      "Giga, which isn't loaded.",
      "It may need another mod too, or another version of the game.",
      "The galaxy map will show its star as a brown dwarf.",
      "Some of its planets or stars won't be visible in the game.",
      "Some of its deposits will be missing.",
    ]);
  });

  it("names several mods in one line", () => {
    expect(missingLines([lacks("planet_class", "A"), lacks("star_class", "B")])[0]).toBe(
      "A and B, which aren't loaded.",
    );
  });

  it("says so when the file names no mod, and nothing where nothing is missing", () => {
    expect(
      missingLines([lacks("modifier"), lacks("planet_feature"), lacks("asteroid_belt")]),
    ).toEqual([
      "A mod that isn't loaded, or another version of the game.",
      "Some of its modifiers will be missing.",
      "Some of its planet features will be missing.",
      "Some of its asteroid belts will look rocky.",
    ]);
    expect(missingLines([])).toEqual([]);
  });
});

it("counts what stays behind", () => {
  expect(
    leftText([
      { kind: "colony", count: 1 },
      { kind: "fleet", count: 3 },
      { kind: "ring_section", count: 2 },
    ]),
  ).toBe("1 colony, 3 fleets and stations, 2 ring world sections");
});

it("counts the moons saved with a system, less habitats, ring world sections and what orbits a moon", () => {
  const structure = {
    change: { structure: { district_set: "habitat", model: "orbital_habitat" } },
  };
  const classes = new Map([
    ["pc_habitat", planetClassView("pc_habitat", false, null, structure)],
    ["pc_barren", planetClassView("pc_barren", false)],
    ["pc_ringworld_seam", planetClassView("pc_ringworld_seam", false, null, { ringworld: true })],
  ]);
  const moon = (id: number, parent: number, planetClass = "pc_barren") =>
    planetSummary({ id, parent, class: planetClass, role: "moon", moon: true });
  const planets = [
    planetSummary({ id: 1, class: "pc_barren", role: "planet" }),
    moon(2, 1),
    moon(3, 1, "pc_habitat"),
    moon(4, 2),
    moon(5, 1, "pc_of_a_mod"),
    planetSummary({ id: 6, class: "pc_ringworld_seam", role: "planet" }),
    moon(7, 6),
  ];
  expect(keptMoons(systemDetails({ planets }), classes)).toBe(2);
  expect(keptPlanets(6, 4)).toBe("6, and 4 moons");
  expect(keptPlanets(6, 0)).toBe("6");
});

it("finds a taken name trimmed and in any case, by what the player reads", () => {
  const sol = savedSystem("sol", { name: { Fixed: "NAME_Sol" } });
  const saved = [savedSystem("Emberfall"), sol];
  const names = new Map([["NAME_Sol", "Sol"]]);
  expect(namedAlready(saved, names, " emberFALL ")?.id).toBe("Emberfall");
  expect(namedAlready(saved, names, "SOL")).toBe(sol);
  expect(namedAlready(saved, names, "Emberfall 2")).toBeNull();
});

it("offers a file name without what no file name can hold", () => {
  expect(exportName('A/B: "C"?')).toBe("A_B_ _C__.json");
});
