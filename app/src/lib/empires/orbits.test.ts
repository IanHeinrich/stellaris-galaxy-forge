import { describe, expect, it } from "vitest";
import type { RelationsBand } from "../../generated/RelationsBand";
import type { Standings } from "../../generated/Standings";
import { circleOf, linkOf, orbitBands, orbitsOf, type GraphShown, type OrbitBands } from "./orbits";
import { pairsOf } from "./standings";

const NOBODY: OrbitBands = { excellent: [], positive: [], neutral: [], tense: [], terrible: [] };
const many = (from: number, n: number) => Array.from({ length: n }, (_, i) => from + i);

const pair = (other: number, relations?: RelationsBand) => ({
  country: 1,
  other,
  pacts: [],
  at_war: false,
  ...(relations === undefined ? {} : { relations, level: 0 }),
});
const STANDINGS: Standings = {
  empires: [
    { country: 1, kind: "empire" },
    { country: 2, kind: "empire" },
    { country: 3, kind: "fallen" },
    { country: 4, kind: "awakened" },
    { country: 5, kind: "empire" },
    { country: 6, kind: "empire" },
  ],
  blocs: [],
  pairs: [pair(2, "neutral"), pair(3, "terrible"), pair(4, "positive"), pair(5)],
};
const ALL: GraphShown = {
  bands: { excellent: true, positive: true, neutral: true, tense: true, terrible: true },
  ties: { war: true, overlord: true, ally: true, pact: true, truce: true },
  fallen: true,
};
const NO_NEUTRAL: GraphShown = { ...ALL, bands: { ...ALL.bands, neutral: false } };
const inOrbit = (shown: GraphShown, standings = STANDINGS) =>
  orbitBands(standings, pairsOf(standings), 1, shown);

describe("who is in the orbits", () => {
  it("is every empire with relations, and not one without", () => {
    expect(inOrbit(ALL)).toEqual({ ...NOBODY, positive: [4], neutral: [2], terrible: [3] });
  });

  it("leaves out the neutral ones, or the fallen empires with the awakened", () => {
    expect(inOrbit(NO_NEUTRAL)).toEqual({ ...NOBODY, positive: [4], terrible: [3] });
    expect(inOrbit({ ...ALL, fallen: false })).toEqual({ ...NOBODY, neutral: [2] });
  });

  it("keeps a neutral one that something else shown ties to the middle", () => {
    const tied = { ...STANDINGS, pairs: [{ ...pair(2, "neutral"), tie: "subject" as const }] };
    expect(inOrbit(NO_NEUTRAL, tied).neutral).toEqual([2]);
    const ties = { ...ALL.ties, overlord: false };
    expect(inOrbit({ ...NO_NEUTRAL, ties }, tied).neutral).toEqual([]);
  });
});

describe("the line between two empires", () => {
  it("is of the strongest tie shown, without the relations once those are hidden", () => {
    const both = { ...pair(2, "neutral"), at_war: true, truce: { after_war: true } };
    expect(linkOf(both, ALL)).toEqual({ band: "neutral", tie: "war" });
    const ties = { ...ALL.ties, war: false };
    expect(linkOf(both, { ...NO_NEUTRAL, ties })).toEqual({ band: null, tie: "truce" });
    expect(linkOf(pair(2, "neutral"), NO_NEUTRAL)).toBeNull();
  });
});

describe("the circle", () => {
  it("has every empire once and in view, and drops the names when they have no room", () => {
    const groups = [
      { bloc: null, countries: many(1, 9) },
      { bloc: null, countries: many(20, 6) },
    ];
    const { spots, arcs, roomy } = circleOf(groups, 1000, 700);
    expect(spots.map((spot) => spot.country)).toEqual([...many(1, 9), ...many(20, 6)]);
    expect(spots.every(({ x, y }) => Math.abs(x) <= 450 && Math.abs(y) <= 320)).toBe(true);
    expect(arcs).toHaveLength(2);
    expect(roomy).toBe(true);
    expect(circleOf([{ bloc: null, countries: many(1, 60) }], 600, 400).roomy).toBe(false);
  });
});

describe("the orbits", () => {
  const far = ({ x, y }: { x: number; y: number }) => Math.hypot(x / 500, y / 350);

  it("have the better relations closer to the middle", () => {
    const { spots } = orbitsOf(
      { ...NOBODY, excellent: [1], tense: [2, 3], terrible: [4] },
      1000,
      700,
    );
    const [best, tense, , worst] = spots.map(far);
    expect(best).toBeLessThan(tense);
    expect(tense).toBeLessThan(worst);
  });

  it("keep an empire off the line of one farther out", () => {
    const { spots } = orbitsOf({ ...NOBODY, positive: [1, 2], terrible: [3, 4] }, 1000, 700);
    const way = ({ x, y }: { x: number; y: number }) => Math.atan2(y, x);
    for (const near of spots.slice(0, 2)) {
      for (const out of spots.slice(2)) expect(Math.abs(way(near) - way(out))).toBeGreaterThan(0.1);
    }
  });

  it("keep every empire in view and clear of the others, with many in one level", () => {
    const bands = { ...NOBODY, positive: many(1, 6), neutral: many(10, 18), terrible: many(40, 3) };
    const { spots, rings } = orbitsOf(bands, 1000, 700);
    expect(new Set(spots.map((spot) => spot.country)).size).toBe(27);
    expect(rings[4]).toMatchObject({ rx: 500, ry: 350 });
    for (const [i, a] of spots.entries()) {
      expect(far(a)).toBeLessThan(1);
      for (const b of spots.slice(0, i)) {
        expect(Math.abs(a.x - b.x) > 60 || Math.abs(a.y - b.y) > 36).toBe(true);
      }
    }
  });
});
