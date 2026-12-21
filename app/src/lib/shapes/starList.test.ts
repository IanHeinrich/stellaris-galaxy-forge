import { describe, expect, it } from "vitest";
import { firstMix, shortStarList, withTicks, type ListedStar } from "./starList";

const star = (key: string, randomOdds: number, regular: boolean): ListedStar => ({
  key,
  odds: 1,
  randomOdds,
  regular,
});
const CLASSES = [
  star("sc_o", 1, false),
  star("sc_g", 10, true),
  star("sc_pulsar", 0, true),
  star("sc_binary_1", 1, false),
];
const keys = (stars: readonly ListedStar[]) => stars.map((s) => s.key);

describe("the short star list", () => {
  it("holds the regular stars, then any other chosen", () => {
    expect(keys(shortStarList(CLASSES, { kind: "random" }))).toEqual(["sc_g", "sc_pulsar"]);
    const one = { kind: "one", class: "sc_o" } as const;
    expect(keys(shortStarList(CLASSES, one))).toEqual(["sc_g", "sc_pulsar", "sc_o"]);
    const mix = { kind: "mix" as const, classes: ["sc_binary_1", "sc_gone"] };
    expect(keys(shortStarList(CLASSES, mix))).toEqual(["sc_g", "sc_pulsar", "sc_binary_1"]);
  });

  it("starts a mix from the regular stars Random rolls, or the one star chosen", () => {
    expect(firstMix(CLASSES, { kind: "random" })).toEqual({ kind: "mix", classes: ["sc_g"] });
    expect(firstMix(CLASSES, { kind: "one", class: "sc_o" })).toEqual({
      kind: "mix",
      classes: ["sc_o"],
    });
    expect(firstMix(CLASSES, { kind: "one", class: "sc_gone" })).toEqual({
      kind: "mix",
      classes: ["sc_g"],
    });
  });

  it("ticks and unticks the listed classes, and leaves the others as they were", () => {
    expect(withTicks(["sc_g", "sc_o"], ["sc_o", "sc_pulsar"], true)).toEqual({
      kind: "mix",
      classes: ["sc_g", "sc_o", "sc_pulsar"],
    });
    expect(withTicks(["sc_g", "sc_o"], ["sc_o", "sc_pulsar"], false)).toEqual({
      kind: "mix",
      classes: ["sc_g"],
    });
  });
});
