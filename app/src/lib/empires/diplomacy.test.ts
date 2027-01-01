import { describe, expect, it } from "vitest";
import { groupedEmpires, overlordChoices, shownEmpires, signed, tieLine } from "./diplomacy";
import { otherEmpire } from "./diplomacyFixture";

const ids = (empires: readonly { country: number }[]) => empires.map((each) => each.country);
const TRUCE = { since: "2290.01.01", ends: "2300.01.01", after_war: true };

describe("an empire's diplomacy", () => {
  it("writes a number with its sign", () => {
    expect([766.4, -1415, 0.2].map(signed)).toEqual(["+766", "−1,415", "0"]);
  });

  it("says the strongest tie of the two on a tile", () => {
    const line = (over: Parameters<typeof otherEmpire>[1]) => tieLine(otherEmpire(1, over));
    expect(line({ tie: "overlord", truce: TRUCE })?.key).toBe("diplomacy.tie.overlord");
    expect(line({ at_war: true, truce: TRUCE })?.key).toBe("diplomacy.tie.at_war");
    expect(line({ truce: TRUCE, kind: "fallen" })?.args).toEqual({ year: "2300" });
    expect(line({ truce: { ...TRUCE, ends: undefined } })?.key).toBe("diplomacy.tie.truce_open");
    expect(line({ kind: "awakened" })?.key).toBe("diplomacy.tie.awakened");
    expect(line({})).toBeNull();
  });

  it("narrows the empires by what is between them and by name, in their order", () => {
    const empires = [
      otherEmpire(1, { pacts: ["embassy"], truce: TRUCE }),
      otherEmpire(2, { pacts: ["commercial"] }),
      otherEmpire(3, { relations: "tense" }),
      otherEmpire(4, { rival: true }),
    ];
    const shown = (filter: Parameters<typeof shownEmpires>[1], query = "") =>
      ids(shownEmpires(empires, filter, query, (id) => `Empire ${id}`));
    expect(shown("all")).toEqual([1, 2, 3, 4]);
    expect(shown("truces")).toEqual([1]);
    expect(shown("pacts")).toEqual([2]);
    expect(shown("hostile")).toEqual([3, 4]);
    expect(shown("hostile", " empire 4")).toEqual([4]);
  });

  it("puts each empire under the one heading that says most of it", () => {
    const empires = [
      otherEmpire(1, { tie: "subject", truce: TRUCE }),
      otherEmpire(2, { at_war: true, relations: "terrible" }),
      otherEmpire(3, { truce: TRUCE, relations: "positive" }),
      otherEmpire(4, { relations: "positive", rival: true }),
      otherEmpire(5, { relations: "excellent" }),
      otherEmpire(6),
      otherEmpire(7, { kind: "fallen", relations: "tense" }),
    ];
    const groups = groupedEmpires(empires).map(({ key, empires }) => [key, ...ids(empires)]);
    expect(groups).toEqual([
      ["ties", 1],
      ["war", 2],
      ["truces", 3],
      ["good", 5],
      ["neutral", 6],
      ["poor", 4],
      ["fallen", 7],
    ]);
  });

  it("offers other empires as the overlord, subjects last and no fallen empire", () => {
    const empires = [
      otherEmpire(1, { tie: "overlord" }),
      otherEmpire(2, { subject: true }),
      otherEmpire(3),
      otherEmpire(4, { kind: "fallen" }),
    ];
    expect(ids(overlordChoices(empires, 1))).toEqual([3, 2]);
  });
});
