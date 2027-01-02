import { expect, it } from "vitest";
import { partHits, searchesPart } from "./partSearch";

const EMPIRES = [
  "Steccashian League",
  "Kel-Azaan Republic",
  "Yondar Hive",
  "Blorg Commonality",
  "Tzynn Empire",
  "Jehetma Dominion",
].map((name, id) => ({ id, name }));
const found = (text: string) => partHits(text, EMPIRES).map((hit) => [hit.part, hit.country]);

it("lists a part for the first few empires by its name alone", () => {
  expect(found("relics")).toEqual([0, 1, 2, 3, 4].map((id) => ["relics", id]));
});

it("lists the part of the empire named beside it, in either order", () => {
  expect(found("leaders jehet")).toEqual([["leaders", 5]]);
  expect(found("Yondar technology")).toEqual([["technologies", 2]]);
  expect(found("relics nobody")).toEqual([]);
});

it("takes the start of a word once it is long enough, and research for technologies", () => {
  expect(searchesPart("rel")).toBe(false);
  expect(searchesPart("relic")).toBe(true);
  expect(found("research blorg")).toEqual([["technologies", 3]]);
  expect(searchesPart("relicsand")).toBe(false);
});
