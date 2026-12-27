/** The builder's arrangements: how many stars they have, their names, and the stars they start with. */
import type { Arrangement } from "../generated/Arrangement";
import type { LayoutDiagram } from "../generated/LayoutDiagram";
import type { PlacedSystem } from "../generated/PlacedSystem";
import type { PlanetClassView } from "../generated/PlanetClassView";
import type { StarClassView } from "../generated/StarClassView";
import type { StarType } from "../generated/StarType";
import { discRadius, type BodyScales } from "./details/discs";
import { isOrdinaryStarBody, singleStarClasses } from "./details/starBody";
import { t, type MessageKey } from "./i18n";
import { slotsFor } from "./multiStar";

/** Every number of stars `arrangements` has a layout for, fewest first. */
export function starCounts(arrangements: readonly Arrangement[]): number[] {
  return [...new Set(arrangements.map((a) => a.stars))].sort((a, b) => a - b);
}

/** What an arrangement is called by how many stars stand together: those in the middle, then each group far out. */
const GROUP_NAMES: Readonly<Partial<Record<string, MessageKey>>> = {
  "2": "edits.multi_star.shape_name.close_pair",
  "1+1": "edits.multi_star.shape_name.distant_companion",
  "3": "edits.multi_star.shape_name.close_trio",
  "2+1": "edits.multi_star.arrangement_name.pair_and_star",
  "1+2": "edits.multi_star.arrangement_name.star_and_pair",
  "1+1+1": "edits.multi_star.shape_name.two_distant_companions",
  "4": "edits.multi_star.arrangement_name.close_four",
  "3+1": "edits.multi_star.arrangement_name.trio_and_star",
  "1+3": "edits.multi_star.arrangement_name.star_and_trio",
  "2+2": "edits.multi_star.arrangement_name.two_pairs",
  "2+1+1": "edits.multi_star.arrangement_name.pair_and_two_stars",
  "1+2+1": "edits.multi_star.arrangement_name.star_pair_and_star",
  "1+1+1+1": "edits.multi_star.arrangement_name.three_companions",
  "3+2": "edits.multi_star.arrangement_name.trio_and_pair",
  "2+3": "edits.multi_star.arrangement_name.pair_and_trio",
  "2+2+1": "edits.multi_star.arrangement_name.two_pairs_and_star",
  "3+3": "edits.multi_star.arrangement_name.two_trios",
  "2+2+2": "edits.multi_star.arrangement_name.three_pairs",
};

/** Two far stars this share of their distance from the middle apart, or less, stand together. */
const TOGETHER = 1 / 3;

/** How many stars of `diagram` stand in the middle, then how many in each group far out, largest first. */
function groupSizes({ stars }: LayoutDiagram): number[] {
  const groups: LayoutDiagram["stars"][] = [];
  for (const star of stars) {
    if (!star.distant) continue;
    const near = groups.filter((group) =>
      group.some(
        (s) => Math.hypot(s.x - star.x, s.y - star.y) <= TOGETHER * Math.min(s.orbit, star.orbit),
      ),
    );
    for (const group of near) groups.splice(groups.indexOf(group), 1);
    groups.push([...near.flat(), star]);
  }
  const middle = stars.filter((star) => !star.distant).length;
  return [middle, ...groups.map((group) => group.length).sort((a, b) => b - a)];
}

function groupsName(diagram: LayoutDiagram): string {
  const sizes = groupSizes(diagram);
  const key = GROUP_NAMES[sizes.join("+")];
  if (key !== undefined) return t(key);
  const [middle, ...far] = sizes;
  return t("edits.multi_star.arrangement_name.other", {
    middle: String(middle),
    far: String(far.reduce((sum, n) => sum + n, 0)),
  });
}

/**
 * What each of `arrangements` is called, by its layout. Two that stand alike are told apart by a
 * number, in the order the core lists them.
 */
export function arrangementNames(arrangements: readonly Arrangement[]): Map<string, string> {
  const seen = new Map<string, number>();
  return new Map(
    arrangements.map(({ layout, diagram }) => {
      const name = groupsName(diagram);
      const n = (seen.get(name) ?? 0) + 1;
      seen.set(name, n);
      return [
        layout,
        n === 1 ? name : t("edits.multi_star.arrangement_name.again", { name, n: String(n) }),
      ];
    }),
  );
}

/**
 * The ordinary stars of `starTypes`, for slots nobody has filled yet: those of the base game that
 * a galaxy has most of come first.
 */
export function ordinaryStars(
  starTypes: readonly StarType[],
  starClasses: ReadonlyMap<string, StarClassView>,
): string[] {
  const singles = singleStarClasses(starClasses);
  const odds = (key: string) => {
    const view = singles.get(key);
    return [view?.regular === true ? 1 : 0, view?.spawn_odds ?? 0];
  };
  return starTypes
    .filter((type) => type.usual && !type.effects && isOrdinaryStarBody(type.key))
    .map((type) => ({ key: type.key, odds: odds(type.key) }))
    .sort((a, b) => b.odds[0] - a.odds[0] || b.odds[1] - a.odds[1])
    .map(({ key }) => key);
}

/**
 * `count` star slots from `stars`: those `starTypes` no longer offer left out, the first ones kept,
 * and each slot past the end given one of `ordinary` that no slot has, while there is one.
 */
export function builderSlots(
  stars: readonly string[],
  count: number,
  starTypes: readonly StarType[] | null,
  ordinary: readonly string[],
): string[] {
  if (starTypes === null) return stars.slice(0, count);
  const offered = new Set(starTypes.map((type) => type.key));
  const kept = stars.filter((star) => offered.has(star)).slice(0, count);
  const fresh = ordinary.filter((star) => !kept.includes(star));
  return slotsFor([...kept, ...fresh], count, kept[0] ?? starTypes[0]?.key);
}

/** Whether two stars of `system` overlap, as the system view draws them. */
export function starsTouch(
  system: PlacedSystem,
  planetClasses: ReadonlyMap<string, PlanetClassView>,
  scales: BodyScales,
): boolean {
  const discs = system.details.planets.flatMap(({ role, class: key, size, layout }) =>
    (role === "primary" || role === "star") && layout?.at
      ? [
          {
            at: layout.at,
            r: discRadius(size, { star: true, view: planetClasses.get(key), scales }),
          },
        ]
      : [],
  );
  return discs.some((a, i) =>
    discs.slice(0, i).some((b) => Math.hypot(a.at[0] - b.at[0], a.at[1] - b.at[1]) < a.r + b.r),
  );
}
