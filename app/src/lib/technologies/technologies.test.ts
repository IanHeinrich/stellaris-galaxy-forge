import { describe, expect, it } from "vitest";
import { t } from "../i18n";
import { searchIndex } from "./search";
import {
  barText,
  filteredRows,
  inGroup,
  leadsTo,
  NO_FILTER,
  requirements,
  rowHeading,
  rowLine,
  statusText,
  technologyGroups,
  technologyRows,
} from "./technologies";
import { CATALOGUE, research, standing } from "./technologyFixture";

const ROWS = technologyRows(CATALOGUE, research());
const BY_KEY = new Map(ROWS.map((row) => [row.def.key, row]));
const INDEX = searchIndex(CATALOGUE);
const keys = (rows: readonly { def: { key: string } }[]) => rows.map((row) => row.def.key);

describe("the technologies of an empire", () => {
  it("stand by area, tier and name", () => {
    expect(keys(ROWS)).toEqual([
      "tech_gift",
      "tech_anti_gravity",
      "tech_hulls",
      "tech_battleships",
      "tech_endless",
    ]);
  });

  it("say how they stand, and a repeatable one its level", () => {
    expect(ROWS.map(statusText)).toEqual([
      "Special unlock",
      "Researched",
      "Researched",
      "Tier 3 is locked",
      "Level 2",
    ]);
  });

  it("say nothing of how they stand while the standings are another catalogue's", () => {
    const rows = technologyRows(CATALOGUE, research({ standings: [standing()] }));
    expect(rows.map((row) => row.standing)).toEqual(CATALOGUE.map(() => null));
    expect(statusText(rows[0])).toBe("");
  });

  it("stand in groups by status, then area and category", () => {
    const groups = technologyGroups(ROWS, ROWS).map(({ label, count }) => `${label} ${count}`);
    expect(groups).toEqual([
      "Researched 3",
      "Options now 0",
      "Possible next 0",
      "Missing prerequisites 1",
      "Tier locked 1",
      "Not an option 0",
      "Special unlocks 1",
      "Repeatable 1",
      "Physics 1",
      "Materials 1",
      "Society 1",
      "New Worlds 1",
      "Engineering 3",
      "Voidcraft 3",
    ]);
    expect(keys(ROWS.filter((row) => inGroup(row, "category:society:New Worlds")))).toEqual([
      "tech_anti_gravity",
    ]);
  });
});

describe("the list", () => {
  const listed = (filter: Partial<typeof NO_FILTER>) =>
    filteredRows(ROWS, INDEX, { ...NO_FILTER, ...filter });

  it("narrows to a mod, the base game and what is unlocked", () => {
    expect(keys(listed({ source: "A Mod" }))).toEqual(["tech_gift"]);
    expect(listed({ source: "" })).toHaveLength(4);
    expect(keys(listed({ unlocks: "ship" }))).toEqual(["tech_hulls", "tech_battleships"]);
    expect(keys(listed({ unlocks: "ship", query: "battleship" }))).toEqual(["tech_battleships"]);
  });

  it("heads its rows by area and tier, and a search's by how each was found", () => {
    expect(rowHeading(listed({})[0])).toBe("Physics · Tier 1");
    const [first, last] = listed({ query: "battleship" });
    expect([rowHeading(first), rowHeading(last)]).toEqual([
      "Matches",
      "Mentioned in the description",
    ]);
  });

  it("says what a search found a row by", () => {
    expect(rowLine(listed({ query: "naval capacity" })[0])).toBe("Improves Naval Capacity");
    expect(rowLine(listed({ query: "battleships" })[0])).toBe("Engineering · Voidcraft");
    expect(rowLine(listed({})[0])).toBe("Materials");
  });
});

describe("what a technology needs", () => {
  it("is met by any of a group, and names what no mod adds", () => {
    const def = { ...CATALOGUE[1], requires: [["tech_gift", "tech_hulls"], ["tech_of_a_mod"]] };
    const needs = requirements(def, BY_KEY);
    expect(needs.map(({ met, missing }) => [met, missing])).toEqual([
      [true, []],
      [false, ["tech_of_a_mod"]],
    ]);
  });

  it("leads back from each to what it opens", () => {
    expect(keys(leadsTo("tech_hulls", ROWS))).toEqual(["tech_battleships"]);
  });
});

it("stands as what the empire sees in its place, and is still found by its own name", () => {
  const shown_as = {
    name: "Grown Hulls",
    description: null,
    icon: null,
    area: "society" as const,
    category: "Biology",
    category_icon: null,
  };
  const { standings } = research();
  const rows = technologyRows(
    CATALOGUE,
    research({ standings: [standing({ shown_as }), ...standings.slice(1)] }),
  );
  const row = rows.find(({ at }) => at === 0);
  expect(row?.def).toMatchObject({ key: "tech_hulls", ...shown_as });
  expect(row?.def.other_names).toEqual(["Corvette Hulls"]);
});

it("names biological ships in words", () => {
  expect(barText({ kind: "ships", category: "bio_ship" })).toBe(
    t("technologies.bar.biological_ships"),
  );
});

it("names the kind of species that founds an empire in words", () => {
  const founders = "individual_machines" as const;
  expect(barText({ kind: "founded_by", founders })).toBe(
    "An empire founded by individual machines",
  );
  expect(barText({ kind: "not_founded_by", founders })).toBe(
    "An empire that wasn't founded by individual machines",
  );
});

it("names any of several conditions once", () => {
  expect(barText({ kind: "needs", names: ["Militarist", "Pacifist"] })).toBe(
    "Militarist or Pacifist",
  );
});
