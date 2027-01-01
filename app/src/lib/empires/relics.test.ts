import { describe, expect, it } from "vitest";
import type { RelicsView } from "../../generated/RelicsView";
import type { RelicView } from "../../generated/RelicView";
import { relicLabel, relicPickRows, relicPickSections } from "./relics";

const relic = (key: string, name: string): RelicView => ({
  key,
  name,
  description: null,
  icon: null,
  event_bound: false,
  source: null,
});
const DEFS = new Map(
  [relic("r_tear", "Celestial Tear"), relic("r_core", "Plasmic Core")].map((def) => [def.key, def]),
);
const VIEW: RelicsView = {
  held: ["r_core"],
  elsewhere: [
    { country: 3, relics: ["r_core", "r_tear"] },
    { country: 5, relics: ["r_tear", "r_of_a_mod_gone"] },
  ],
  effects: [{ relic: "r_tear", lines: ["+1 wonder"] }],
};
const rows = relicPickRows(VIEW, DEFS, (country) => `Empire ${country}`);

const shown = (query: string) =>
  relicPickSections(rows, query).map(({ title, rows }) => [
    title,
    rows.map(({ label, from, held }) => [label, from?.country ?? null, held]),
  ]);

describe("the relics an empire can be given", () => {
  it("lists those it lacks under each empire that has one, then every relic", () => {
    expect(shown("")).toEqual([
      [
        "From another empire",
        [
          ["Celestial Tear", 3, false],
          ["Celestial Tear", 5, false],
        ],
      ],
      [
        "New relic",
        [
          ["Celestial Tear", null, false],
          ["Plasmic Core", null, true],
        ],
      ],
    ]);
    expect(rows[0].effects).toEqual(["+1 wonder"]);
  });

  it("finds a relic by the empire that has it", () => {
    expect(shown("empire 5")).toEqual([["From another empire", [["Celestial Tear", 5, false]]]]);
    expect(shown("nothing")).toEqual([]);
  });

  it("makes the key of a relic the game data lacks readable", () => {
    expect(relicLabel("r_sgf_lost_relic")).toBe("Sgf Lost Relic");
  });
});
