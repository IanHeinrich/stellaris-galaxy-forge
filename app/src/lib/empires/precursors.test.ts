import { describe, expect, it } from "vitest";
import { dayOneFlags, systemNode } from "../../test/builders";
import { precursorChoices } from "./precursors";

describe("the precursors a system page offers", () => {
  it("are those with a region in the galaxy given, in definition order", () => {
    const defs = [
      { key: "precursor_1", name: "Vultaum" },
      { key: "precursor_2", name: "Yuht" },
      { key: "precursor_3", name: "First League" },
    ];
    const systems = [
      systemNode({ id: 1, flags: dayOneFlags("precursor_3", "guardian") }),
      systemNode({ id: 2, flags: dayOneFlags("precursor_1") }),
    ];
    expect(precursorChoices(systems, defs)).toEqual([
      { key: "precursor_1", name: "Vultaum", index: 0 },
      { key: "precursor_3", name: "First League", index: 2 },
    ]);
  });
});
