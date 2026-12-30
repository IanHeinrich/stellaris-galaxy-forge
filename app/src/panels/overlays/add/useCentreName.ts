import { isCentreStar } from "../../../lib/details/orbitReach";
import { useSystemNames } from "../../../store/browserRows";
import { useSystemGeometry } from "../../../store/galaxy/systemGeometry";
import { useSystemBodyNamer } from "../../useBodyName";

/**
 * What a new planet of `system` goes round, by name, where the system has several stars: the one
 * at its centre, or the system itself when they all stand off it. Null where it has one star.
 */
export function useCentreName(system: number): string | null {
  const { layout } = useSystemGeometry(system);
  const [systemName] = useSystemNames([system]);
  const nameOf = useSystemBodyNamer(system);
  const stars = layout.bodies.filter((body) => body.star);
  if (stars.length < 2) return null;
  const centre = stars.find(isCentreStar);
  return centre === undefined ? systemName : (nameOf(centre.id) ?? `#${centre.id}`);
}
