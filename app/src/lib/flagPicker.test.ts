import { describe, expect, it } from "vitest";
import type { FlagRow } from "../generated/FlagRow";
import { t, wordingText } from "./i18n";
import {
  chipGroup,
  flagButton,
  flagChips,
  flagPickRows,
  flagSections,
  groupChip,
  groupsByName,
  CHECKING,
  type FlagGroupKind,
} from "./flagPicker";

const row = (name: string, over: Partial<FlagRow> = {}): FlagRow => ({
  level: "system",
  name,
  label: name,
  set: true,
  template: null,
  sources: ["vanilla"],
  ...over,
});

const at = {
  held: new Set(["guardian"]),
  query: "",
  chip: "All" as const,
  regions: new Map([["precursor_1", 0]]),
  systems: null,
  groups: groupsByName(
    new Map<FlagGroupKind, string[]>([
      ["precursor_regions", ["precursor_1"]],
      ["spawn_markers", ["guardian"]],
      ["set_by_event", ["guardian"]],
      ["only_tested", ["giga_probe"]],
    ]),
  ),
  freeRefusal: null,
};

describe("the flag picker's rows", () => {
  it("say each flag's group, its label and where it comes from, and which it has", () => {
    const rows = flagPickRows(
      "system",
      [
        row("guardian"),
        row("precursor_1", { label: "Vultaum" }),
        row("giga_probe", { set: false, sources: ["Gigastructural Engineering"] }),
      ],
      at,
    );
    expect(rows.map((r) => [r.name, r.line, r.held, r.region])).toEqual([
      ["guardian", "Spawn marker · base game", true, null],
      ["precursor_1", "Precursor region · Vultaum · base game", false, 0],
      ["giga_probe", "Only tested · Gigastructural Engineering", false, null],
    ]);
    expect(flagButton(rows[0])).toMatchObject({ text: "Has it", disabled: true });
    expect(flagButton(rows[1])).toMatchObject({ text: "Add", disabled: false });
  });

  it("lead with a typed name the catalogue lacks, and carry the core's refusal of it", () => {
    const free = flagPickRows("system", [row("my_flag_two")], { ...at, query: " my_flag " })[0];
    expect(free).toMatchObject({
      name: "my_flag",
      free: true,
      line: "Nothing in your game sets or tests it",
    });

    const refused = flagPickRows("system", [], {
      ...at,
      query: "a b",
      freeRefusal: "A flag name has no spaces",
    })[0];
    expect(refused.line).toBe("A flag name has no spaces");
    expect(flagButton(refused)).toMatchObject({
      disabled: true,
      title: "A flag name has no spaces",
    });

    const unanswered = flagPickRows("system", [], {
      ...at,
      query: "new_flag",
      freeRefusal: undefined,
    })[0];
    expect(flagButton(unanswered)).toMatchObject({ disabled: true, title: t(CHECKING) });

    const unread = flagPickRows("system", null, { ...at, query: "new_flag" });
    expect(unread.map((r) => [r.name, r.line])).toEqual([["new_flag", ""]]);
    expect(flagButton(unread[0])).toMatchObject({ text: "Add", disabled: false });

    expect(flagPickRows("system", [row("my_flag")], { ...at, query: "my_flag" })).toHaveLength(1);
    expect(flagPickRows("system", [], { ...at, query: "x", chip: "spawn_markers" })).toEqual([]);
  });

  it("leave out the names the scripts build when they run, in a search or a group", () => {
    const built = [
      row("$LEADER_ID$", { template: { kind: "parameter" } }),
      row("prospected_by@from", {
        template: { kind: "scoped", base: "prospected_by", scope: "from" },
      }),
      row("@unknown_variable", { template: { kind: "unresolved_variable" } }),
      row("guardian"),
    ];
    for (const chip of ["All", "spawn_markers"] as const) {
      expect(flagPickRows("system", built, { ...at, chip }).map((r) => r.name)).toEqual([
        "guardian",
      ]);
    }
  });

  it("are all listed, however many there are", () => {
    const rows = flagPickRows(
      "system",
      Array.from({ length: 6712 }, (_, i) => row(`flag_${i}`)),
      at,
    );
    expect(flagSections(rows)).toEqual([{ title: "", rows }]);
    expect(flagSections([])).toEqual([]);
  });
});

describe("the flag picker's chips", () => {
  it("are All, then each group, the mods' in one drop-down", () => {
    const chips = flagChips([
      { group: { kind: "precursor_regions" }, count: 9 },
      { group: { kind: "mod", name: "Giga" }, count: 3 },
    ]);
    expect(chips.map((c) => [c.chip, wordingText(c), c.menu && t(c.menu.label)])).toEqual([
      ["All", "All", undefined],
      ["precursor_regions", "Precursor regions", undefined],
      ["mod:Giga", "Giga", "Mod"],
    ]);
    expect(chipGroup(groupChip({ kind: "mod", name: "Giga" }))).toEqual({
      kind: "mod",
      name: "Giga",
    });
    expect(chipGroup("All")).toBeNull();
  });

  it("count the systems with a system's flag, none of them for a flag of anything else", () => {
    const systems = new Map([["guardian", 4]]);
    const rows = [row("guardian"), row("precursor_1")];
    const counts = (of: Map<string, number> | null) =>
      flagPickRows("system", rows, { ...at, systems: of }).map((each) => [each.name, each.systems]);
    expect(counts(systems)).toEqual([
      ["guardian", 4],
      ["precursor_1", 0],
    ]);
    expect(counts(null)).toEqual([
      ["guardian", null],
      ["precursor_1", null],
    ]);
  });
});
