import type { PlanetSummary } from "../../../../generated/PlanetSummary";
import { moonHosts } from "../../../../lib/addBody";
import { documentCapabilities } from "../../../../lib/capabilities";
import { shownBodyName } from "../../../../lib/details/labels";
import type { PlanetLook } from "../../../../lib/details/picker";
import { planetPageOffers, type PlanetOffers } from "../../../../lib/details/planetOffers";
import { hasRingCheckbox } from "../../../../lib/details/ring";
import { isStar } from "../../../../lib/details/starBody";
import { useFileSessionStore } from "../../../../store/fileSessionStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import type { LookParts } from "../../../overlays/builders/look";
import { useGivenNames } from "../../../useBodyName";
import type { BodyRead } from "./bodySources";

/** Whether `body` is a star: drawn as a star class, or of a class the game flags a star. */
export function useIsStar(body: PlanetSummary | null): boolean {
  const planetClasses = useGameDataStore((s) => s.planetClasses);
  const starClasses = useGameDataStore((s) => s.starClasses);
  if (body === null) return false;
  return isStar(body, { planetClasses, starClasses });
}

/** The name the body of `read` goes by, whether it is a star, and what the document offers to edit. */
export function useBodyOffers({ details, summary, listed }: BodyRead): {
  name: string;
  star: boolean;
  offers: PlanetOffers;
} {
  const names = useGameDataStore((s) => s.names);
  const planetClasses = useGameDataStore((s) => s.planetClasses);
  const starClasses = useGameDataStore((s) => s.starClasses);
  const capabilities = useFileSessionStore((s) => documentCapabilities(s));
  const given = useGivenNames(details);
  const star = useIsStar(summary);
  const body = { class: summary.class, moon: summary.moon, ring: summary.ring === true };
  const ringable = listed && hasRingCheckbox(body, planetClasses, starClasses);
  const moonHost =
    listed &&
    moonHosts(details.planets, { planetClasses, starClasses }).some(({ id }) => id === summary.id);
  return {
    name: shownBodyName(summary, given, names),
    star,
    offers: planetPageOffers(capabilities, { star, ringable, moonHost }),
  };
}

/** How the planet or star of `read` looks and which parts of that `offers` can change; null for none. */
export function lookOf(
  { page, summary }: BodyRead,
  offers: PlanetOffers,
): { parts: LookParts; current: PlanetLook } | null {
  const parts = {
    model: offers.model,
    landscape: offers.landscape && page !== null,
    ring: offers.ring,
  };
  if (!Object.values(parts).some(Boolean)) return null;
  const current = {
    model: summary.entity_name ?? null,
    landscape: page?.landscape ?? null,
    ring: summary.ring === true,
  };
  return { parts, current };
}
