import { describe, expect, it } from "vitest";
import type { PairView } from "../../generated/PairView";
import type { Standings } from "../../generated/Standings";
import type { OwnerEntry } from "./ownership";
import {
  BAND_COLORS,
  byBloc,
  byOpinion,
  empiresAlone,
  gridGroups,
  pairBetween,
  pairsOf,
  PICKED_COLORS,
  PLAIN_COLORS,
  strongestTie,
} from "./standings";

const pair = (country: number, other: number, over: Partial<PairView> = {}): PairView => ({
  country,
  other,
  pacts: [],
  at_war: false,
  ...over,
});

const STANDINGS: Standings = {
  empires: [1, 2, 3, 4, 5, 6].map((country) => ({ country, kind: "empire" })),
  blocs: [
    { head: { kind: "overlord", id: 5 }, countries: [4, 5], members: [] },
    { head: { kind: "federation", id: 9 }, name: "League", countries: [1, 2, 3], members: [1, 2] },
  ],
  pairs: [
    pair(1, 2, { tie: "federation", level: 400, relations: "positive" }),
    pair(1, 6, { level: -1500, relations: "terrible" }),
    pair(4, 5, { tie: "overlord" }),
  ],
};

const owner = (id: number): [number, OwnerEntry] => [
  id,
  { id, label: `E${id}`, colors: { outline: 1, fill: 2 }, kind: "country" },
];
const TABLE = new Map([1, 2, 3, 4, 5, 6].map(owner));

describe("two empires of the standings", () => {
  const pairs = pairsOf(STANDINGS);

  it("are found in either order, with the tie as the first of them sees it", () => {
    expect(pairBetween(pairs, 4, 5)?.tie).toBe("overlord");
    expect(pairBetween(pairs, 5, 4)).toMatchObject({ country: 5, other: 4, tie: "subject" });
  });

  it("are nothing to each other where they haven't met", () => {
    expect(pairBetween(pairs, 2, 6)).toBeNull();
  });

  it("show the strongest thing between them", () => {
    const truce = { after_war: true };
    expect(strongestTie(pair(1, 2, { at_war: true, tie: "subject" }))).toBe("war");
    // The other empire is the subject, so the first is its overlord.
    expect(strongestTie(pair(1, 2, { tie: "subject", truce }))).toBe("overlord");
    expect(strongestTie(pair(1, 2, { tie: "federation", truce }))).toBe("ally");
    expect(strongestTie(pair(1, 2, { truce, pacts: ["research"] }))).toBe("truce");
    expect(strongestTie(pair(1, 2, { pacts: ["embassy", "research"] }))).toBe("pact");
    expect(strongestTie(pair(1, 2, { pacts: ["embassy"] }))).toBeNull();
  });
});

describe("the colours of the map", () => {
  it("are one for each bloc, and plain for an empire in none", () => {
    const table = byBloc(TABLE, STANDINGS);
    const colors = [...table.values()].map((entry) => entry.colors);
    expect(colors[0]).toEqual(colors[2]);
    expect(colors[3]).toEqual(colors[4]);
    expect(colors[0]).not.toEqual(colors[3]);
    expect(colors[5]).toEqual(PLAIN_COLORS);
    expect(table.get(1)?.label).toBe("E1");
  });

  it("tell what the others are to the empire picked", () => {
    const table = byOpinion(TABLE, STANDINGS, 1);
    expect(table.get(1)?.colors).toEqual(PICKED_COLORS);
    expect(table.get(2)?.colors).toEqual(BAND_COLORS.positive);
    expect(table.get(6)?.colors).toEqual(BAND_COLORS.terrible);
    expect(table.get(4)?.colors).toEqual(PLAIN_COLORS);
  });
});

describe("the grid's empires", () => {
  it("stand by bloc, the largest first and an overlord before its subjects, then the rest", () => {
    expect(gridGroups(STANDINGS).map((group) => group.countries)).toEqual([[1, 2, 3], [5, 4], [6]]);
    expect(empiresAlone(STANDINGS)).toEqual([6]);
  });
});
