import { describe, expect, it } from "vitest";
import { traitTotals } from "./traitTotals";

const council = (...lines: string[]) => [{ heading: "Council", lines }];

describe("a leader's trait totals", () => {
  it("adds the same bonus under the same heading, up and down", () => {
    expect(
      traitTotals([
        council("+5% Research Speed", "+0.1 Unity"),
        council("+6% Research Speed", "+0.2 Unity"),
        [{ heading: "Governor", lines: ["+5% Research Speed"] }, ...council("-20% Research Speed")],
      ]),
    ).toEqual([
      { heading: "Council", lines: ["-9% Research Speed", "+0.3 Unity"] },
      { heading: "Governor", lines: ["+5% Research Speed"] },
    ]);
  });

  it("colours a total by whether it is good, not by its sign", () => {
    expect(
      traitTotals([
        council("§G+3%§! Happiness", "§R+10%§! Upkeep", "§R+5§! Crime", "+5% Collateral Damage"),
        council("§R-5%§! Happiness", "§G-4%§! Upkeep", "§G-5§! Crime", "+5% Collateral Damage"),
      ]),
    ).toEqual(council("§R-2%§! Happiness", "§R+6%§! Upkeep", "0 Crime", "+10% Collateral Damage"));
  });

  it("keeps a percentage apart from an amount", () => {
    expect(
      traitTotals([council("+5% Unity"), council("+5 Unity"), council("+1% Unity")])[0].lines,
    ).toEqual(["+6% Unity", "+5 Unity"]);
  });

  it("leaves out what a condition is over", () => {
    expect(
      traitTotals([
        council("+1 Stability", "When NOT at war:", "+4 Stability"),
        council("+2 Stability"),
      ]),
    ).toEqual(council("+3 Stability"));
  });

  it("is empty where no two traits give the same bonus", () => {
    expect(traitTotals([council("+1 Stability"), council("+1 Unity", "§GImmortal§!")])).toEqual([]);
  });
});
