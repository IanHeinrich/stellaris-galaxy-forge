import { describe, expect, it } from "vitest";
import { SAVE_CAPABILITIES, SCENARIO_CAPABILITIES } from "./capabilities";
import { toolTakes } from "./tools";

describe("the Shape tool", () => {
  it("is offered on a scenario and a 4.x save, and not on a 3.x save", () => {
    expect(toolTakes(SCENARIO_CAPABILITIES, "shape")).toBe(true);
    expect(toolTakes(SAVE_CAPABILITIES, "shape")).toBe(true);
    const oldSave = { ...SAVE_CAPABILITIES, added_systems: false, bulk_add_systems: false };
    expect(toolTakes(oldSave, "shape")).toBe(false);
  });
});

describe("the Flag brush", () => {
  it("is offered on a save, which adds and removes system flags, and not on a scenario", () => {
    expect(toolTakes(SAVE_CAPABILITIES, "flag")).toBe(true);
    expect(toolTakes(SCENARIO_CAPABILITIES, "flag")).toBe(false);
    const noSystemFlags = { ...SAVE_CAPABILITIES.flags, system: false };
    expect(toolTakes({ ...SAVE_CAPABILITIES, flags: noSystemFlags }, "flag")).toBe(false);
  });
});
