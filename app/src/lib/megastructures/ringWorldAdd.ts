/**
 * What the Add megastructure dialog says of a whole ring world: the stage each quadrant is added
 * at, and what clearing the system for it deletes.
 */
import type { RingStage } from "../../generated/RingStage";
import type { RingWorldClearing } from "../../generated/RingWorldClearing";
import { t, type MessageKey } from "../i18n";
import { listed } from "../text";

/** The quadrants, in the order the game spawns them. */
export const QUADRANTS = ["A", "B", "C", "D"] as const;

const STAGE_LABELS: Record<RingStage, MessageKey> = {
  finished: "edits.ring_world.stage_finished",
  frame: "edits.ring_world.stage_frame",
  ruined: "edits.ring_world.stage_ruined",
  damaged: "edits.ring_world.stage_damaged",
  restored: "edits.ring_world.stage_restored",
};

/** The stages a quadrant is offered at, as the grid's columns name them; a restored ring is not. */
export const RING_STAGES: readonly { stage: RingStage; label: MessageKey }[] = (
  ["finished", "frame", "ruined", "damaged"] as const
).map((stage) => ({ stage, label: STAGE_LABELS[stage] }));

/** The stages of the grid a ring is offered at: those not in `refused`. */
export function offeredStages(refused: readonly RingStage[]): RingStage[] {
  return RING_STAGES.map(({ stage }) => stage).filter((stage) => !refused.includes(stage));
}

/** Every quadrant finished, as the dialog opens. */
export const ALL_FINISHED: readonly RingStage[] = QUADRANTS.map(() => "finished");

export const QUADRANTS_LABEL: MessageKey = "edits.ring_world.quadrants";
export const SIZE_LABEL: MessageKey = "edits.ring_world.size";
/** What the picks say under why a size's ring is refused, when another size's ring fits. */
export const OTHER_SIZE: MessageKey = "edits.ring_world.other_size";
export const SET_ALL: MessageKey = "edits.ring_world.set_all";
export const PLANETS_LABEL: MessageKey = "edits.ring_world.planets";
export const LEAVE_PLANETS: MessageKey = "edits.ring_world.keep";
export const CLEAR_PLANETS: MessageKey = "edits.ring_world.clear";
/** What the dialog says before Add of a whole ring world. */
export const RING_WRITTEN: MessageKey = "edits.ring_world.written";
export const NOTHING_TO_CLEAR: MessageKey = "edits.ring_world.nothing_to_clear";

/**
 * The warning before Add when the system is cleared: "Clearing deletes 6 planets, 2 moons and
 * 1 belt, and the colony on Lachium I." Each body is named by `nameOf`.
 */
export function clearingWarning(
  clearing: RingWorldClearing,
  nameOf: (body: number) => string,
): string {
  const planets = clearing.bodies.length - clearing.moons;
  const parts = [
    planets > 0 ? t("counts.planet", { n: planets }) : null,
    clearing.moons > 0 ? t("counts.moon", { n: clearing.moons }) : null,
    clearing.belts > 0 ? t("counts.belt", { n: clearing.belts }) : null,
  ].filter((part) => part !== null);
  if (parts.length === 0) return t(NOTHING_TO_CLEAR);
  const colonies = clearing.colonies.map(nameOf);
  const structures = clearing.megastructures.map((row) => nameOf(row.body));
  const also = [
    colonies.length === 0
      ? null
      : t("edits.ring_world.also_colonies", { n: colonies.length, names: listed(colonies, "and") }),
    structures.length === 0
      ? null
      : t("edits.ring_world.also_megastructures", {
          n: structures.length,
          names: listed(structures, "and"),
        }),
  ].filter((part) => part !== null);
  const things = listed(parts, "and");
  return also.length === 0
    ? t("edits.ring_world.clearing_warning", { things })
    : t("edits.ring_world.clearing_warning_also", { things, also: listed(also, "and") });
}

/**
 * Why the system can't be cleared: a starbase orbits a planet clearing would delete, which the
 * core refuses. Null when it can.
 */
export function clearRefusal(
  clearing: RingWorldClearing,
  nameOf: (body: number) => string,
): string | null {
  if (clearing.starbase_bodies.length === 0) return null;
  const bodies = listed(clearing.starbase_bodies.map(nameOf), "and");
  return t("edits.ring_world.clear_refused", { bodies });
}

/** Why Clear is off while the dialog reads what clearing deletes. */
export const CLEARING_LOADING: MessageKey = "edits.ring_world.clearing_loading";

/** Why the dialog can't say what clearing deletes. */
export function clearingUnread(why: string): string {
  return t("edits.ring_world.clearing_unread", { why });
}
