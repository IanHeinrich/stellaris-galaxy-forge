import { expect, it } from "vitest";
import type { Arrangement } from "../generated/Arrangement";
import type { PlacedSystem } from "../generated/PlacedSystem";
import type { StarClassView } from "../generated/StarClassView";
import {
  arrangement,
  placedNode,
  regularStarView,
  saveBody,
  starClassView,
  starType,
  systemDetails,
} from "../test/builders";
import {
  arrangementNames,
  builderSlots,
  ordinaryStars,
  starCounts,
  starsTouch,
} from "./arrangements";
import { VANILLA_BODY_SCALES } from "./details/discs";

/** An arrangement of `middle` stars at the centre and one star far out at each angle of `far`. */
function standing(layout: string, middle: number, ...far: number[]): Arrangement {
  const near = Array.from({ length: middle }, (_, i) => ({
    x: i * 20,
    y: 0,
    orbit: i * 20,
    distant: false,
  }));
  const out = far.map((degrees) => {
    const at = (degrees * Math.PI) / 180;
    return { x: 400 * Math.cos(at), y: 400 * Math.sin(at), orbit: 400, distant: true };
  });
  const stars = [...near, ...out];
  return arrangement(layout, stars.length, layout, 1, { diagram: { stars } });
}

const names = (...arrangements: Arrangement[]) => [...arrangementNames(arrangements).values()];

it("counts the stars the install has arrangements for, however many", () => {
  const offered = [6, 3, 2, 5, 2].map((n, i) => arrangement(`layout_${i}`, n, "", 1));
  expect(starCounts(offered)).toEqual([2, 3, 5, 6]);
  expect(starCounts([])).toEqual([]);
});

it("names an arrangement by which of its stars stand together", () => {
  expect(
    names(
      standing("a", 2),
      standing("b", 1, 0),
      standing("c", 3),
      standing("d", 1, 0, 180),
      standing("e", 1, 0, 4),
      standing("f", 2, 0, 4),
      standing("g", 2, 0, 4, 180, 184),
    ),
  ).toEqual([
    "Close pair",
    "Distant companion",
    "Close trio",
    "Two distant companions",
    "Star and a distant pair",
    "Two pairs, far apart",
    "Three pairs, far apart",
  ]);
});

it("gives two arrangements that stand alike different names, and one with no name of its own its counts", () => {
  expect(
    names(standing("a", 2, 0), standing("b", 2, 90), standing("c", 2, 180), standing("d", 5, 0)),
  ).toEqual([
    "Pair and a distant star",
    "Pair and a distant star (2)",
    "Pair and a distant star (3)",
    "5 in the middle, 1 far out",
  ]);
});

const classes = new Map<string, StarClassView>(
  [
    { ...regularStarView("sc_k", "pc_k_star"), spawn_odds: 5 },
    { ...regularStarView("sc_g", "pc_g_star"), spawn_odds: 9 },
    { ...starClassView("sc_modded", "pc_modded_star"), spawn_odds: 90 },
    { ...regularStarView("sc_black_hole", "pc_black_hole"), spawn_odds: 50 },
  ].map((view) => [view.key, view]),
);
const TYPES = ["pc_black_hole", "pc_modded_star", "pc_k_star", "pc_g_star"].map((key) =>
  starType(key),
);

it("puts the game's commonest ordinary stars first, and no black hole", () => {
  expect(ordinaryStars(TYPES, classes)).toEqual(["pc_g_star", "pc_k_star", "pc_modded_star"]);
  const storm = { ...starType("pc_g_star"), effects: true };
  const rare = starType("pc_k_star", false);
  expect(ordinaryStars([storm, rare], classes)).toEqual([]);
});

it("fills an empty slot with an ordinary star no other slot has, and keeps those picked", () => {
  const ordinary = ordinaryStars(TYPES, classes);
  expect(builderSlots([], 2, TYPES, ordinary)).toEqual(["pc_g_star", "pc_k_star"]);
  expect(builderSlots(["pc_k_star"], 3, TYPES, ordinary)).toEqual([
    "pc_k_star",
    "pc_g_star",
    "pc_modded_star",
  ]);
  expect(builderSlots(["pc_gone", "pc_black_hole"], 2, TYPES, ordinary)).toEqual([
    "pc_black_hole",
    "pc_g_star",
  ]);
  expect(builderSlots(["pc_black_hole"], 5, TYPES, ordinary)).toEqual([
    "pc_black_hole",
    "pc_g_star",
    "pc_k_star",
    "pc_modded_star",
    "pc_black_hole",
  ]);
});

it("finds two stars that overlap, and not a planet beside its star", () => {
  const sun = saveBody(1, "pc_g_star", [0, 0], 0, 20);
  const placed = (...planets: PlacedSystem["details"]["planets"]): PlacedSystem => ({
    node: placedNode(6, 0, 0),
    details: systemDetails({ id: 6, planets }),
    roll: null,
  });
  const touch = (system: PlacedSystem) => starsTouch(system, new Map(), VANILLA_BODY_SCALES);
  expect(touch(placed(sun, saveBody(2, "pc_m_star", [3, 0], 3, 20)))).toBe(true);
  expect(touch(placed(sun, saveBody(2, "pc_m_star", [300, 0], 300, 20)))).toBe(false);
  expect(touch(placed(sun, saveBody(2, "pc_barren", [3, 0], 3, 20, sun)))).toBe(false);
});
