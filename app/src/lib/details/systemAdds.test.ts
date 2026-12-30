import { describe, expect, it } from "vitest";
import { knownProblem } from "../../test/builders";
import { SAVE_CAPABILITIES, SCENARIO_CAPABILITIES } from "../capabilities";
import { systemAdds, turnedOffReason } from "./systemAdds";

/** What a save from before 4.0 supports of what the adds need. */
const OLD_SAVE = {
  ...SAVE_CAPABILITIES,
  geometry: false,
  add_bodies: false,
  add_megastructures: "none",
} as const;

describe("what each kind of document adds to a system", () => {
  it("is a planet, a belt and a megastructure in a save", () => {
    expect(systemAdds(SAVE_CAPABILITIES, false)).toEqual(["planet", "belt", "megastructure"]);
  });

  it("is a megastructure, an ambient object and a modifier in a scenario, and a zone where the mod has them", () => {
    expect(systemAdds(SCENARIO_CAPABILITIES, false)).toEqual([
      "megastructure",
      "ambientObject",
      "modifier",
    ]);
    expect(systemAdds(SCENARIO_CAPABILITIES, true)).toEqual([
      "megastructure",
      "ambientObject",
      "modifier",
      "zone",
    ]);
  });

  it("is nothing in a save from before 4.0", () => {
    expect(systemAdds(OLD_SAVE, false)).toEqual([]);
  });
});

describe("an add whose edit is turned off", () => {
  const ADD = "AddMegastructure";
  const off = (...ops: string[]) => [knownProblem({ ops })];

  it("says why, and only that one is off", () => {
    const reason = turnedOffReason("belt", SAVE_CAPABILITIES, off("AddBelt"));
    expect(reason).toContain("4.7");
    expect(turnedOffReason("planet", SAVE_CAPABILITIES, off("AddBelt"))).toBeNull();
  });

  it("stays on while another edit it makes is on, which a scenario has none of", () => {
    expect(turnedOffReason("megastructure", SAVE_CAPABILITIES, off(ADD))).toBeNull();
    const all = off(ADD, "AddHabitat", "AddRingWorld");
    expect(turnedOffReason("megastructure", SAVE_CAPABILITIES, all)).toContain("4.7");
    expect(turnedOffReason("megastructure", SCENARIO_CAPABILITIES, off(ADD))).toContain("4.7");
  });

  it("stays on for a warning, and for a problem with some content only", () => {
    const warned = [knownProblem({ ops: ["AddBelt"], level: "warn" })];
    const some = [knownProblem({ ops: ["AddBelt"], content: "icy_asteroid_belt" })];
    expect(turnedOffReason("belt", SAVE_CAPABILITIES, warned)).toBeNull();
    expect(turnedOffReason("belt", SAVE_CAPABILITIES, some)).toBeNull();
  });
});
