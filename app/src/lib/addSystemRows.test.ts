import { describe, expect, it } from "vitest";
import type { PickSummary } from "../generated/PickSummary";
import type { SpecialLayout } from "../generated/SpecialLayout";
import type { StarClassView } from "../generated/StarClassView";
import {
  clusterPick,
  detail,
  megastructureTypeView,
  pickSummary,
  starClassView,
} from "../test/builders";
import {
  addGroups,
  allEntries,
  entryKey,
  hasRandomParts,
  placingOf,
  visibleEntries,
  type AddEntry,
} from "./addSystemRows";

const star = (view: StarClassView, name: string, over: Partial<AddEntry> = {}): AddEntry =>
  ({
    kind: "star",
    view,
    name,
    summary: undefined,
    common: false,
    crisis: false,
    ...over,
  }) as AddEntry;
const layout = (
  key: string,
  over: Partial<SpecialLayout> = {},
  card: Partial<PickSummary> = {},
): AddEntry & { kind: "layout" } => ({
  kind: "layout",
  pick: {
    layout: {
      key,
      label: detail(key),
      unique: false,
      capped: false,
      in_galaxy: 0,
      dlc: null,
      group: null,
      ...over,
    },
    summary: pickSummary(card),
  },
});

const RUIN = { kind: "megastructure", key: "gate_ruined", name: "Ruined Gateway" } as const;
const TYPES = new Map(
  Object.entries({ gate_ruined: megastructureTypeView("gate_ruined", { variant: "ruined" }) }),
);
const G = star(starClassView("sc_g", "pc_g_star"), "G", { common: true });
const HOLE = star(starClassView("sc_hole", "pc_black_hole"), "Black Hole");
const PAIR = star(starClassView("sc_pair", "pc_g_star", "pc_m_star"), "A pair");
const SCRIPT = star(
  { ...starClassView("sc_field", "pc_g_star"), spawn_odds: 0, localised: false },
  "sc_field",
);
const RANDOM: AddEntry = { kind: "stars", count: 2, name: "Random binary" };
const SOL = layout("Sol", { unique: true });
const PLAIN = layout("Wood", {}, { named_bodies: [{ key: "x", name: "Elm", every: true }] });
const GATE = layout("Gate", { unique: true }, { comes_with: [RUIN] });
const MODDED = layout("Zed", { group: "Zeta Mod" });
const CLUSTER: AddEntry = { kind: "cluster", pick: clusterPick() };
const ALL = [PAIR, SCRIPT, HOLE, G, RANDOM, PLAIN, SOL, MODDED, GATE, CLUSTER];
const groups = () => addGroups(ALL, ["Sol"], ["star:sc_g", "gone"], TYPES);
const held = (id: string) =>
  groups()
    .find((g) => g.id === id)
    ?.entries.map(entryKey);

describe("the rows of the window", () => {
  it("stand in groups by star count and by what they are, a random system first", () => {
    expect(groups().map(({ label, entries }) => `${label} ${entries.length}`)).toEqual([
      "Pinned 1",
      "Recent 1",
      "Common stars 1",
      "All stars 4",
      "One star 1",
      "Two stars 2",
      "Black holes and exotic 1",
      "Internal 1",
      "Special systems 5",
      "Unique 2",
      "Clusters 1",
      "Ruined megastructures 1",
      "Other 1",
      "Zeta Mod 1",
    ]);
    expect(held("stars")).toEqual(["star:sc_g", "stars:2", "star:sc_pair", "star:sc_hole"]);
    expect(held("ruined")).toEqual(["Gate"]);
  });

  it("are all listed but the script-only ones, also for a group the tree doesn't have", () => {
    const all = allEntries(groups()).map(entryKey);
    expect(all).toHaveLength(9);
    expect(all).not.toContain("star:sc_field");
    expect(visibleEntries(groups(), "gone", "").map(entryKey)).toEqual(all);
  });

  it("are found by name, planet and what they come with", () => {
    const found = (query: string) => visibleEntries(groups(), null, query).map(entryKey);
    expect(found(" BINARY ")).toEqual(["stars:2"]);
    expect(found("elm")).toEqual(["Wood"]);
    expect(found("gateway")).toEqual(["Gate"]);
  });

  it("each place what their key says", () => {
    expect([G, RANDOM, CLUSTER, SOL].map((entry) => placingOf(entryKey(entry)))).toEqual([
      { kind: "system", pick: { kind: "class", star_class: "sc_g" } },
      { kind: "system", pick: { kind: "stars", count: 2 } },
      { kind: "cluster", cluster: "junk_ratlings" },
      { kind: "system", pick: { kind: "layout", layout: "Sol" } },
    ]);
  });

  it("have random parts unless a layout is the same each time", () => {
    const fixed = { planets: { min: 3, max: 3 } };
    expect(hasRandomParts(G)).toBe(true);
    expect(hasRandomParts(layout("a", {}, fixed))).toBe(false);
    expect(hasRandomParts(layout("a", {}, { planets: { min: 3, max: 4 } }))).toBe(true);
    expect(hasRandomParts(layout("a", {}, { ...fixed, moons: "some_layouts" }))).toBe(true);
  });
});
