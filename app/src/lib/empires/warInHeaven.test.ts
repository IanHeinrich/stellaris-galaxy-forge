import { describe, expect, it } from "vitest";
import type { FallenPower } from "../../generated/FallenPower";
import type { WarInHeaven } from "../../generated/WarInHeaven";
import { canStart, conditions, firsts, rivals } from "./warInHeaven";

const power = (country: number, over: Partial<FallenPower> = {}): FallenPower => ({
  country,
  kind: "ordinary",
  awake: false,
  unfit: null,
  ...over,
});
const save = (fallen: FallenPower[], over: Partial<WarInHeaven> = {}): WarInHeaven => ({
  stage: "none",
  dlc: true,
  fallen,
  ...over,
});
const ids = (powers: readonly FallenPower[]) => powers.map(({ country }) => country);
const unmet = (of: WarInHeaven) =>
  conditions(of)
    .filter(({ met }) => !met)
    .map(({ key }) => key);

describe("who can fight a War in Heaven", () => {
  it("lets a machine empire wake first and never as the rival", () => {
    const both = save([power(1, { kind: "machine" }), power(2)]);
    expect(ids(firsts(both))).toEqual([1, 2]);
    expect(ids(rivals(both, 2))).toEqual([]);
    expect(ids(rivals(both, 1))).toEqual([2]);
    expect(canStart(both)).toBe(true);
  });

  it("keeps the one that is awake as the first", () => {
    const one = save([power(1), power(2, { awake: true }), power(3)]);
    expect(ids(firsts(one))).toEqual([2]);
    expect(ids(rivals(one, 2))).toEqual([1, 3]);
  });
});

describe("what a save lacks for one", () => {
  it("names nothing when it can have one", () => {
    expect(unmet(save([power(1), power(2)]))).toEqual([]);
  });

  it("counts the hives as one", () => {
    const hives = save([
      power(1, { kind: "hive" }),
      power(2, { kind: "hive", unfit: "absorbed_hive" }),
    ]);
    expect(unmet(hives)).toEqual(["two"]);
    expect(canStart(hives)).toBe(false);
  });

  it("names a war, weak fleets, the DLC and a war that has been", () => {
    expect(unmet(save([power(1, { unfit: "at_war" }), power(2)]))).toEqual(["peace"]);
    expect(unmet(save([power(1, { unfit: "too_weak" }), power(2)]))).toEqual(["power"]);
    expect(unmet(save([power(1), power(2)], { dlc: false, stage: "begun" }))).toEqual([
      "dlc",
      "new",
    ]);
  });

  it("names the rival when only a machine empire is asleep", () => {
    const left = save([power(1, { awake: true }), power(2, { kind: "machine" })]);
    expect(unmet(left)).toEqual(["rival"]);
    expect(canStart(left)).toBe(false);
  });

  it("names one reason each when the two lack different things", () => {
    const two = save([power(1, { unfit: "at_war" }), power(2, { unfit: "too_weak" })]);
    expect(unmet(two)).toEqual(["peace", "power"]);
  });
});
