import type { Span } from "../../generated/Span";
import { starText, type LayoutAdd } from "../../lib/addSystem";
import type { AddEntry } from "../../lib/addSystemRows";
import { t } from "../../lib/i18n";
import { arrangementsOf } from "../../lib/multiStar";
import { valueOf } from "../../lib/read";
import { listed } from "../../lib/text";
import { useGameDataStore } from "../../store/gameDataStore";

/** "3 to 8 planets", "5 planets" or "No planets". */
export function planetsText({ min, max }: Span): string {
  if (max === 0) return t("fields.add_system.no_planets");
  return min === max
    ? t("counts.planet", { n: max })
    : t("fields.add_system.planets_between", { min: String(min), n: max });
}

/** How many planets a random system of several stars can have, or null before the layouts are read. */
export function useRandomPlanets(entry: AddEntry): Span | null {
  const arrangements = valueOf(useGameDataStore((s) => s.arrangements));
  if (entry.kind !== "stars" || arrangements === null) return null;
  const offered = arrangementsOf(arrangements, entry.count);
  if (offered.length === 0) return null;
  return {
    min: Math.min(...offered.map((a) => a.planets.min)),
    max: Math.max(...offered.map((a) => a.planets.max)),
  };
}

/** A special or saved system's stars, planets and belts, or a cluster's systems and planets, as words. */
export function specialFacts(
  entry: Extract<AddEntry, { kind: "layout" | "cluster" | "saved" }>,
): string[] {
  const { summary } = entry.pick;
  const belts =
    summary.belts.max > 0 && summary.belts.min === summary.belts.max
      ? [t("counts.belt", { n: summary.belts.max })]
      : [];
  const holds = [planetsText(summary.planets), ...belts];
  return entry.kind === "cluster"
    ? [t("counts.system", { n: entry.pick.cluster.layouts.length }), ...holds]
    : [starText(summary.star_classes.map((c) => c.name)), ...holds];
}

/** The line under a row's name. */
export function useRowFacts(entry: AddEntry, how: LayoutAdd["kind"]): string[] {
  const random = useRandomPlanets(entry);
  switch (entry.kind) {
    case "star":
      return entry.summary === undefined ? [] : [planetsText(entry.summary.planets)];
    case "stars":
      return random === null ? [] : [planetsText(random)];
    case "layout":
    case "cluster":
    case "saved": {
      const with_ = how === "built" ? (entry.pick.summary.comes_with ?? []) : [];
      return [
        ...specialFacts(entry),
        listed(
          with_.map((planting) => planting.name),
          "comma",
        ),
      ];
    }
  }
}
