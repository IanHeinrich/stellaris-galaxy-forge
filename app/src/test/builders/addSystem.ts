import type { Arrangement } from "../../generated/Arrangement";
import type { StarType } from "../../generated/StarType";
import type { ClusterMember } from "../../generated/ClusterMember";
import type { ClusterPick } from "../../generated/ClusterPick";
import type { SpecialCluster } from "../../generated/SpecialCluster";
import type { PickSummary } from "../../generated/PickSummary";
import type { MessageRef } from "../../generated/MessageRef";
import type { SavedSystemList } from "../../generated/SavedSystemList";
import type { SavedSystemPick } from "../../generated/SavedSystemPick";
import type { SpecialLayout } from "../../generated/SpecialLayout";
import type { SpecialPick } from "../../generated/SpecialPick";
import { msg } from "../../lib/i18n";
import { detail } from "./common";

/** An Add system pick's card: one class M star with two to five planets, and nothing else. */
export function pickSummary(over: Partial<PickSummary> = {}): PickSummary {
  return {
    star_classes: [{ key: "sc_m", name: "Class M Star" }],
    star_description: null,
    planets: { min: 2, max: 5 },
    max_moons: 0,
    moons: "never",
    belts: { min: 0, max: 0 },
    belt_kinds: [],
    asteroids: { min: 0, max: 0 },
    named_bodies: [],
    notable_classes: [],
    modifiers: [],
    rings: "never",
    dlc: null,
    max_instances: null,
    in_galaxy: null,
    ...over,
  };
}

/** A Special menu cluster with its card: the Junk Ratlings, three systems and two lanes, none in the galaxy. */
export function clusterPick(
  over: Partial<SpecialCluster> = {},
  card: Partial<PickSummary> = {},
): ClusterPick {
  return {
    cluster: {
      key: "junk_ratlings",
      label: detail("Junk Ratlings"),
      story_kept: msg("core.cluster.junk_ratlings.story_kept"),
      layouts: ["ratling_1_1", "ratling_1_2", "ratling_1_3"],
      lanes: 2,
      in_galaxy: 0,
      dlc: null,
      ...over,
    },
    summary: pickSummary(card),
  };
}

/** One system of a cluster's roll, called `name`, whose place is taken. */
export function clusterMember(name: string, over: Partial<ClusterMember> = {}): ClusterMember {
  return { layout: "ratling_1_1", name, x: 0, y: 0, star_class: "sc_m", refused: null, ...over };
}

/** One of My systems called `name`, whose id is the same: a class M star with four planets, missing nothing. */
export function savedSystem(
  name: string,
  over: Partial<SavedSystemPick> = {},
  card: Partial<PickSummary> = {},
): SavedSystemPick {
  return {
    id: name,
    name: { Typed: name },
    saved: "2025-11-28",
    game: "4.6.2",
    summary: pickSummary({ planets: { min: 4, max: 4 }, ...card }),
    missing: [],
    ...over,
  };
}

/** My systems holding `systems`, and why each other file there can't be read. */
export function savedList(systems: SavedSystemPick[], unread: MessageRef[] = []): SavedSystemList {
  return { systems, unread };
}

/** An arrangement of the builder: a close pair at the centre unless its stars are given. */
export function arrangement(
  layout: string,
  stars: number,
  name: string,
  share: number,
  over: Partial<Arrangement> = {},
): Arrangement {
  const distant = (i: number) => over.shape === "distant_companion" && i === stars - 1;
  return {
    layout,
    stars,
    shape: stars === 3 ? "close_trio" : "close_pair",
    name,
    odds: share * 10,
    share,
    planets: { min: 3, max: 11 },
    diagram: {
      stars: Array.from({ length: stars }, (_, i) => ({
        x: distant(i) ? 120 : i * 10 - 10,
        y: 0,
        orbit: distant(i) ? 120 : 10,
        distant: distant(i),
      })),
    },
    ...over,
  };
}

/** A star type a slot offers, named by its key, usual unless told. */
export function starType(key: string, usual = true): StarType {
  return { key, name: `Named ${key}`, usual, effects: false };
}

/** The special system `key`, not in the galaxy, of no DLC and from no mod. */
export const specialPick = (
  key: string,
  label: string,
  extra: Partial<SpecialLayout> = {},
  card: Partial<PickSummary> = {},
  varies = false,
): SpecialPick => ({
  layout: {
    key,
    label: detail(label),
    unique: false,
    capped: false,
    in_galaxy: 0,
    dlc: null,
    group: null,
    ...extra,
  },
  summary: pickSummary({
    ...(extra.capped ? { max_instances: 1, in_galaxy: extra.in_galaxy } : {}),
    ...card,
  }),
  varies,
});
