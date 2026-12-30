import { useMemo } from "react";
import type { PlacedSystem } from "../../generated/PlacedSystem";
import type { PlanetSummary } from "../../generated/PlanetSummary";
import type { Span } from "../../generated/Span";
import { starText } from "../../lib/addSystem";
import type { AddEntry } from "../../lib/addSystemRows";
import { isAsteroidClass, isHabitatClass, isRingSectionClass } from "../../lib/details/spawnFacts";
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
export function useRowFacts(entry: AddEntry): string[] {
  const random = useRandomPlanets(entry);
  switch (entry.kind) {
    case "star":
      return entry.summary === undefined ? [] : [planetsText(entry.summary.planets)];
    case "stars":
      return random === null ? [] : [planetsText(random)];
    case "layout":
    case "cluster":
    case "saved": {
      const with_ = entry.pick.summary.comes_with ?? [];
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

/**
 * The planets of `systems`, none of their stars, moons, asteroids, habitats or ring world
 * sections; null before they are known.
 */
export function usePlanets(
  systems: readonly PlacedSystem[] | null,
): readonly PlanetSummary[] | null {
  const planetClasses = useGameDataStore((s) => s.planetClasses);
  return useMemo(
    () =>
      systems?.flatMap((system) =>
        system.details.planets.filter(
          (body) =>
            body.role === "planet" &&
            !isAsteroidClass(body.class, planetClasses) &&
            !isHabitatClass(body.class, planetClasses) &&
            !isRingSectionClass(body.class, planetClasses),
        ),
      ) ?? null,
    [systems, planetClasses],
  );
}

/** "6, from a possible 3 to 8" once a system is rolled, else how many it can have. */
export function rolledPlanets(span: Span, rolled: number | null): string {
  if (rolled === null || span.min === span.max) return planetsText(span);
  return t("fields.add_system.planets_rolled", {
    count: rolled,
    min: String(span.min),
    max: String(span.max),
  });
}
