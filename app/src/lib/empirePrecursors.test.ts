import { describe, expect, it } from "vitest";
import { SYSTEMS } from "../store/fixture";
import {
  giveLinks,
  heldName,
  precursorOptions,
  regionNearEmpire,
  searchesPrecursors,
  searchRowName,
} from "./empirePrecursors";
import type { PrecursorChoice } from "./precursors";

const REGIONS: PrecursorChoice[] = [
  { key: "precursor_1", name: "Vultaum", index: 0 },
  { key: "precursor_5", name: "Cybrex", index: 4 },
];
const NAMES = new Map(REGIONS.map((r) => [r.key, r.name]));

/** The fixture galaxy with `key`'s flag on system `id`, owned by country 7 at system 0. */
function galaxy(id: number, key: string) {
  return new Map(
    SYSTEMS.map((s) => [
      s.id,
      {
        ...s,
        owner: s.id === 0 ? 7 : null,
        flags: s.id === id ? [{ name: key, value: { kind: "plain" as const, date: 0 } }] : [],
      },
    ]),
  );
}

describe("the legend line and the search row", () => {
  it("name the empire and what it holds", () => {
    expect(heldName({ kind: "none" }, NAMES)).toBe("None");
    const given = { kind: "given" as const, precursor: "precursor_5" };
    expect(searchRowName("United Nations of Earth", given, NAMES)).toBe(
      "United Nations of Earth — Precursor: Cybrex",
    );
    expect(heldName({ kind: "other" }, NAMES)).toBe("One Galaxy Forge doesn't know");
  });

  it("answer the word precursor or a precursor's name, not two letters", () => {
    expect(searchesPrecursors("precursor", REGIONS)).toBe(true);
    expect(searchesPrecursors("Precurs", REGIONS)).toBe(true);
    expect(searchesPrecursors("cybrex", REGIONS)).toBe(true);
    expect(searchesPrecursors("cy", REGIONS)).toBe(false);
    expect(searchesPrecursors("sol", REGIONS)).toBe(false);
  });
});

describe("the precursors on offer", () => {
  it("lists those with a region here, disabling the ones the install can't give", () => {
    const options = precursorOptions(REGIONS, [
      { key: "precursor_1", refused: "unwritable" },
      { key: "precursor_5" },
      { key: "precursor_zroni_1" },
    ]);
    expect(options.map((o) => [o.name, o.disabledReason])).toEqual([
      ["Vultaum", "Galaxy Forge can't give this precursor yet."],
      ["Cybrex", undefined],
    ]);
    const links = giveLinks(
      ["precursor_1", "precursor_5"],
      [
        { country: 0, held: { kind: "none" } },
        { country: 1, held: { kind: "given", precursor: "precursor_1" } },
      ],
      options,
      (id) => `Empire ${id}`,
    );
    expect(links).toEqual([{ country: 0, precursor: "precursor_5", text: "Give Empire 0 Cybrex" }]);
  });

  it("counts a region as near within five jumps of the empire's systems", () => {
    expect(regionNearEmpire(galaxy(3, "precursor_5"), 7, 0, "precursor_5")).toBe(true);
    expect(regionNearEmpire(galaxy(5, "precursor_5"), 7, 0, "precursor_5")).toBe(false);
    expect(regionNearEmpire(galaxy(3, "precursor_5"), 9, 5, "precursor_5")).toBe(false);
  });
});
