/**
 * The op that deletes a save's ring world whole, which bodies and megastructures of a system
 * belong to one, and the sentence the confirm asks.
 */
import { RING_WORLD_ROW_PREFIXES, RING_WORLD_SEGMENT_PREFIXES } from "../../generated/constants";
import type { MegastructureView } from "../../generated/MegastructureView";
import type { Op } from "../../generated/Op";
import type { PlanetPage } from "../../generated/PlanetPage";
import type { SystemDetails } from "../../generated/SystemDetails";
import type { Asking } from "../asking";
import { t, type MessageKey } from "../i18n";
import { listed } from "../text";
import { colonyParts } from "../details/planetRemoval";

export const DELETE_RING_WORLD: MessageKey = "details.removal.delete_ring_world";

/** The op that deletes every ring world of `system`. */
export function deleteRingWorldOp(system: number): Op {
  return { type: "DeleteRingWorld", system };
}

/** Whether a body of `planetClass` is a ring world segment. */
export function isRingSegment(planetClass: string): boolean {
  return RING_WORLD_SEGMENT_PREFIXES.some((prefix) => planetClass.startsWith(prefix));
}

/**
 * Whether a megastructure of `kind` is part of a ring world: as the install in `types` says for a
 * type it defines, by its key otherwise. The core decides the same way.
 */
export function isRingRow(kind: string, types?: ReadonlyMap<string, MegastructureView>): boolean {
  const type = types?.get(kind);
  if (type !== undefined) return type.ring_world;
  return RING_WORLD_ROW_PREFIXES.some((prefix) => kind.startsWith(prefix));
}

/** What deleting the ring worlds of a system takes. */
export interface RingWorldParts {
  /** The segments and their moons. */
  planets: number[];
  /** Those of `planets` with a colony. */
  colonised: number[];
  /** The ring world megastructures. */
  rows: number[];
}

/** The parts of every ring world in `details`, its rows as the install in `types` says. */
export function ringWorldParts(
  details: SystemDetails,
  types: ReadonlyMap<string, MegastructureView>,
): RingWorldParts {
  const going = new Set(details.planets.filter((p) => isRingSegment(p.class)).map((p) => p.id));
  let grew = true;
  while (grew) {
    grew = false;
    for (const p of details.planets) {
      if (p.parent !== null && going.has(p.parent) && !going.has(p.id)) {
        going.add(p.id);
        grew = true;
      }
    }
  }
  const planets = details.planets.filter((p) => going.has(p.id));
  return {
    planets: planets.map((p) => p.id),
    colonised: planets.filter((p) => p.colonised).map((p) => p.id),
    rows: details.megastructures.filter((m) => isRingRow(m.kind, types)).map((m) => m.id),
  };
}

/** A colony that goes with the ring: its planet's name and page. */
export interface RingColony {
  planet: string;
  page: PlanetPage;
}

/**
 * The question before deleting the ring world in the system named `system`, whose `planets`
 * planets go with `colonies` on them.
 */
export function deleteRingWorldQuestion(
  system: string,
  planets: number,
  colonies: readonly RingColony[],
): Asking {
  const removed =
    planets === 0
      ? t("details.removal.ring_removed_none")
      : t("details.removal.ring_removed", { n: planets });
  const colony = settled(colonies);
  return {
    title: t("details.removal.ask.delete_ring_world", { system }),
    text: colony === null ? [removed] : [removed, colony],
  };
}

/** What the confirm says of the colonies that go first; `null` for none. */
function settled(colonies: readonly RingColony[]): string | null {
  const [first, ...rest] = colonies;
  if (first === undefined) return null;
  if (rest.length === 0) {
    return t("details.removal.ring_colony", {
      planet: first.planet,
      parts: colonyParts(first.page),
    });
  }
  const names = listed(
    colonies.map((c) => c.planet),
    "and",
  );
  return t("details.removal.ring_colonies", { names });
}
