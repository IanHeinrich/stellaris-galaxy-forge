import { describe, expect, it } from "vitest";
import type { RelicsView } from "../../generated/RelicsView";
import type { RelicView } from "../../generated/RelicView";
import { everyRelic, heldRelics, matchingRelics, relicEffects, relicLabel } from "./relics";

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
  held: ["r_core", "r_of_a_mod_gone"],
  elsewhere: [
    { country: 3, relics: ["r_core", "r_tear"] },
    { country: 5, relics: ["r_tear", "r_of_a_mod_gone"] },
  ],
  effects: [{ relic: "r_tear", lines: ["+10% Monthly Unity", "Seal Range: +1", "Opens a door"] }],
};
const empire = (country: number) => `Empire ${country}`;

describe("the relics of an empire", () => {
  it("lists those it has in the order it got them, one the game data lacks by its key", () => {
    expect(heldRelics(VIEW, DEFS, empire).map(({ label }) => label)).toEqual([
      "Plasmic Core",
      "Of A Mod Gone",
    ]);
  });

  it("lists every relic once to add, with each empire that has it", () => {
    const every = everyRelic(VIEW, DEFS, empire);
    expect(
      every.map(({ label, held, holders }) => [label, held, holders.map(({ name }) => name)]),
    ).toEqual([
      ["Celestial Tear", false, ["Empire 3", "Empire 5"]],
      ["Plasmic Core", true, ["Empire 3"]],
    ]);
  });

  it("finds a relic to add by an empire that has it", () => {
    const found = (query: string) =>
      matchingRelics(everyRelic(VIEW, DEFS, empire), query).map(({ key }) => key);
    expect(found("empire 5")).toEqual(["r_tear"]);
    expect(found("core")).toEqual(["r_core"]);
    expect(found("nothing")).toEqual([]);
  });

  it("parts the amount from what it changes, and keeps a sentence whole", () => {
    expect(relicEffects(VIEW, "r_tear")).toEqual([
      { name: "Monthly Unity", amount: "+10%" },
      { name: "Seal Range", amount: "+1" },
      { name: "Opens a door", amount: null },
    ]);
    expect(relicEffects(VIEW, "r_core")).toEqual([]);
  });

  it("makes the key of a relic the game data lacks readable", () => {
    expect(relicLabel("r_sgf_lost_relic")).toBe("Sgf Lost Relic");
  });
});
