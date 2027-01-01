import { describe, expect, it } from "vitest";
import { search, searchIndex } from "./search";
import { CATALOGUE } from "./technologyFixture";
import { slips, wordsOf } from "./words";

const INDEX = searchIndex(CATALOGUE);
const found = (query: string) =>
  search(INDEX, query).map(({ at, as }) => [CATALOGUE[at].name, as] as const);

describe("a search of technologies", () => {
  it("puts what has its words before what only its description mentions", () => {
    expect(found("battleship")).toEqual([
      ["Battleships", "match"],
      ["Artificial Dragonscales", "described"],
    ]);
  });

  it.each([
    ["corvette", "Corvette Hulls"],
    ["naval capacity", "Battleships"],
    ["uniform scales", "Artificial Dragonscales"],
    ["dragonscales", "Artificial Dragonscales"],
    ["how do i unlock battleships", "Battleships"],
  ])("finds %j by its name or what it does", (query, name) => {
    expect(found(query)[0]).toEqual([name, "match"]);
  });

  it("forgives a slip, and says it was one", () => {
    expect(found("battelships")[0]).toEqual(["Battleships", "close"]);
  });

  it.each([
    ["big ships", "Battleships"],
    ["BBs", "Battleships"],
    ["arcology", "Anti-Gravity Engineering"],
  ])("knows what players mean by %j", (query, name) => {
    expect(found(query)[0]).toEqual([name, "related"]);
  });

  it("finds nothing for what nothing is like, or for no words", () => {
    expect(found("zzzzqqqq")).toEqual([]);
    expect(found("  ")).toEqual([]);
  });

  it("says what it was found by", () => {
    const [first] = search(INDEX, "naval capacity");
    expect([first.by, first.text]).toEqual(["effect", "Naval Capacity"]);
  });
});

describe("the words of a search", () => {
  it("drop accents, apostrophes and plurals", () => {
    expect(wordsOf("Élite Ships' glass")).toEqual(["elite", "ship", "glass"]);
  });

  it.each([
    ["laser", "laser", 0],
    ["laser", "lasre", 1],
    ["laser", "lazers", 2],
    ["laser", "battleship", 3],
  ])("%s is %s but for %i slips", (a, b, off) => {
    expect(slips(a, b, 2)).toBe(off);
  });
});
