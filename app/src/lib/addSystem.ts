import type { DlcNeed } from "../generated/DlcNeed";
import type { Feature } from "../generated/Feature";
import type { LeftOut } from "../generated/LeftOut";
import type { PickSummary } from "../generated/PickSummary";
import type { SaveMeta } from "../generated/SaveMeta";
import type { SystemNode } from "../generated/SystemNode";
import { ADDED_SYSTEMS_FROM_MAJOR, GALAXY_REACH } from "../generated/constants";
import { messageText, msg, t, type MessageKey, type MessageRef } from "./i18n";
import { listed } from "./text";
import type { Span } from "../generated/Span";
import { versionNumber } from "./version";

export const NEEDS_GAME_DATA: MessageKey = "edits.add_system.needs_game_data";
export const NEEDS_STELLARIS_4: MessageKey = "edits.add_system.needs_stellaris_4";
export const ADDED_THIS_SESSION: MessageKey = "edits.add_system.added_this_session";
export const DELETABLE_UNTIL_REOPENED: MessageKey = "edits.add_system.deletable_until_reopened";

/** What the added chip says on hover; a document that deletes any system sets no limit on deleting it. */
export function addedChipTitle(deletesHeld: boolean): string {
  return t(deletesHeld ? "edits.add_system.added_chip" : "edits.add_system.added_chip_deletable");
}

/** What the placing rules read about the open save and the spot. */
export interface PlaceFacts {
  meta: SaveMeta | null;
  gameData: boolean;
  /** The save's galaxy radius; 0 when it records none. */
  radius: number;
  x: number;
  y: number;
  /** The system nearest the spot, when the galaxy has any. */
  nearest: { name: string; distance: number } | null;
}

/**
 * Why a system cannot be added, and which of the spot's limits the map should draw: another
 * system on the spot itself, or the circle `reach` from the centre that a system
 * may stand within, which it is past.
 */
export type AddRefusal =
  | { reason: string; limit: null }
  | { reason: string; limit: "tooClose" }
  | { reason: string; limit: "outside"; reach: number };

/** Whether the save's version is Stellaris 4 or later, the only saves the core adds a system to. */
export function isStellaris4(meta: SaveMeta | null): boolean {
  const major = Number(versionNumber(meta?.version ?? "")?.split(".")[0]);
  return Number.isFinite(major) && major >= ADDED_SYSTEMS_FROM_MAJOR;
}

/** Why the core would refuse a system at the spot, checked as it checks, or null when it would take one. */
export function addSystemRefusal(facts: PlaceFacts): AddRefusal | null {
  if (!facts.gameData) return { reason: t(NEEDS_GAME_DATA), limit: null };
  if (!isStellaris4(facts.meta)) return { reason: t(NEEDS_STELLARIS_4), limit: null };
  const reach = facts.radius * GALAXY_REACH;
  if (reach > 0 && Math.hypot(facts.x, facts.y) > reach) {
    const reason = t("edits.add_system.too_far", { reach: String(Math.floor(reach)) });
    return { reason, limit: "outside", reach };
  }
  const near = facts.nearest;
  if (near && near.distance === 0) {
    return { reason: t("edits.add_system.same_point", { name: near.name }), limit: "tooClose" };
  }
  return null;
}

/** The systems among `ids` added this session, in the order given. */
export function addedAmong(
  systems: ReadonlyMap<number, SystemNode>,
  ids: readonly number[],
): number[] {
  return ids.filter((id) => systems.get(id)?.added === true);
}

/**
 * The menu entry that deletes the `added` systems of a selection and skips the `skipped` the
 * file already held, or null when none was added.
 */
export function deleteAddedLabel(added: number, skipped: number): string | null {
  if (added === 0) return null;
  const systems = msg("counts.added_system", { n: added });
  return skipped === 0
    ? t("edits.add_system.delete_added", { systems })
    : t("edits.add_system.delete_added_skips", { systems, n: skipped });
}

/** One labelled line of a pick's hover card. */
export interface CardLine {
  label: string;
  text: string;
}

/** What a pick's hover card says: what it can produce, then how this galaxy and save stand with it. */
export interface PickCardCopy {
  lines: CardLine[];
  /** What the galaxy has of a layout, in the warning colour once it has all the game places, or any of one with no limit; null for others. */
  unique: { text: string; warn: boolean } | null;
  /** The warning that the save's own copy keeps the layout's event chain; null when it has no copy. */
  storyKept: string | null;
  /** The line saying the save lacks the layout's DLC; null when it has it or needs none. */
  missingDlc: string | null;
  /** The line saying the layout's event chain uses the rest of its cluster; null for a layout no cluster holds. */
  clusterSystems: string | null;
}

/**
 * What a system added from a layout comes without, in the words a player would use. The rest of
 * its cluster has a sentence of its own, `CLUSTER_SYSTEMS`.
 */
const LEFT_OUT_WORDS: Record<Exclude<LeftOut, "cluster_systems">, MessageKey> = {
  pre_ftl_civilisation: "edits.add_system.left_out.pre_ftl_civilisation",
  colony: "edits.add_system.left_out.colony",
  empire: "edits.add_system.left_out.empire",
  fleets: "edits.add_system.left_out.fleets",
  starbase: "edits.add_system.left_out.starbase",
  anomaly: "edits.add_system.left_out.anomaly",
  dig_site: "edits.add_system.left_out.dig_site",
  spawned_planets: "edits.add_system.left_out.spawned_planets",
  ambient_objects: "edits.add_system.left_out.ambient_objects",
};

export const CLUSTER_SYSTEMS: MessageKey = "edits.add_system.cluster_systems";

/** "3–11" for a span, "3" when its ends meet. */
export function spanText({ min, max }: Span): string {
  return min === max ? `${min}` : `${min}–${max}`;
}

function featureText(features: Feature[]): string {
  return listed(
    features.map((f) =>
      f.every ? f.name : t("edits.add_system.feature_sometimes", { name: f.name }),
    ),
    "comma",
  );
}

/** How many notable names a cluster's card has room for. */
const CLUSTER_NOTABLE = 4;

/** What stands out in `summary` that `planets` doesn't name, each once; a cluster's cut short. */
function notableText(summary: PickSummary, planets: readonly string[], cluster: boolean): string {
  const said = new Set(planets);
  const features = [...summary.named_bodies, ...summary.notable_classes].filter(({ name }) => {
    if (said.has(name)) return false;
    said.add(name);
    return true;
  });
  if (!cluster || features.length <= CLUSTER_NOTABLE) return featureText(features);
  const first = features.slice(0, CLUSTER_NOTABLE - 1);
  return t("edits.pick_card.notable_more", {
    names: featureText(first),
    n: features.length - first.length,
  });
}

/** The star classes a pick can have: "Class G Star or Class K Star", or how many when they are many. */
export function starText(names: string[]): string {
  if (names.length > 3) return t("edits.add_system.one_of_classes", { n: names.length });
  return listed(names, "or");
}

/** A cluster a card is about, by the note that its event chain stays with those already there. */
export interface ClusterName {
  storyKept: MessageRef;
}

/**
 * How the open document takes a layout: built here, with what its script plants when `extras`, or
 * as a statement whose script the game runs, which plants it all and checks no DLC here.
 */
export type LayoutAdd = { kind: "built"; extras: boolean } | { kind: "script" };

const BUILT_WITH_EXTRAS: LayoutAdd = { kind: "built", extras: true };

/** What is known beside a pick's summary. */
export interface PickKnown {
  /** The names of the planets listed beside the card. */
  planets?: readonly string[];
  /** The system that has the layout's event chain already, as the map names it. */
  storyAt?: string;
  /** Whether the pick is a layout or a cluster, whose count says it is there; a star's is of its class. */
  layout?: boolean;
  /** How many of the systems that have it are the ones being changed, which are no reason not to. */
  own?: number;
}

/**
 * What the galaxy has of a pick; null where there is nothing to say, or its event chain's line says
 * it. The count of a pick with no limit speaks of it only for a `layout`, and `own` of the systems
 * counted aren't spoken of.
 */
function galaxyNote(summary: PickSummary, layout: boolean, own: number): PickCardCopy["unique"] {
  const here = (summary.in_galaxy ?? 0) - own;
  if (own > 0 && here <= 0) return null;
  const cap = summary.max_instances;
  const kept = (summary.story_kept ?? null) !== null;
  if (cap === null) {
    if (!layout || here === 0 || kept) return null;
    return { text: t("edits.pick_card.already_here", { here }), warn: true };
  }
  if (here >= cap)
    return { text: t("edits.pick_card.unique_already", { n: cap, here }), warn: true };
  if (here > 0) return { text: t("edits.pick_card.unique_so_far", { n: cap, here }), warn: false };
  // Another layout's system can hold the story, so "not in this galaxy yet" would deny the line on it.
  return kept ? null : { text: t("edits.pick_card.unique_none", { n: cap }), warn: false };
}

/**
 * The card of the pick called `name`, or of a cluster, leaving out the lines it has nothing for.
 * Built without extras, what the layout plants is listed under Comes without; left to the game's
 * script, neither list applies.
 */
export function pickCard(
  summary: PickSummary,
  name: string | ClusterName,
  how: LayoutAdd = BUILT_WITH_EXTRAS,
  { planets = [], storyAt, layout = false, own = 0 }: PickKnown = {},
): PickCardCopy {
  const lines: CardLine[] = [];
  const add = (label: string, text: string) => {
    if (text !== "") lines.push({ label, text });
  };
  const stars = summary.star_classes.map((c) => c.name);
  if (typeof name === "string") add(t("edits.pick_card.star"), starText(stars));
  else add(t("edits.pick_card.stars"), listed(stars, "and"));
  add(t("edits.pick_card.planets"), spanText(summary.planets));
  if (summary.belts.max > 0) {
    const kinds = featureText(summary.belt_kinds);
    add(
      t("edits.pick_card.belts"),
      kinds === ""
        ? spanText(summary.belts)
        : t("edits.pick_card.belts_kinds", { span: spanText(summary.belts), kinds }),
    );
  }
  add(t("edits.pick_card.notable"), notableText(summary, planets, typeof name !== "string"));
  add(t("edits.pick_card.modifiers"), featureText(summary.modifiers));
  const planted = (summary.comes_with ?? []).map((planting) => planting.name);
  const without = summary.comes_without ?? [];
  const leftOut = without.flatMap((left) =>
    left === "cluster_systems" ? [] : [t(LEFT_OUT_WORDS[left])],
  );
  if (how.kind === "built") {
    add(t("edits.pick_card.comes_with"), how.extras ? listed(planted, "comma") : "");
    add(
      t("edits.pick_card.comes_without"),
      listed([...(how.extras ? [] : planted), ...leftOut], "comma"),
    );
  }
  if (summary.dlc) add(t("edits.pick_card.dlc"), summary.dlc.name);
  const kept = (summary.story_kept ?? null) !== null;
  const unique = galaxyNote(summary, layout, own);
  const storyKept = !kept
    ? null
    : storyAt !== undefined
      ? t("edits.pick_card.story_kept", { name: storyAt })
      : typeof name === "string"
        ? t("edits.pick_card.story_kept_somewhere")
        : messageText(name.storyKept);
  const dlc = summary.dlc;
  const missingDlc =
    how.kind === "built" && dlc && !dlc.met
      ? t("edits.pick_card.missing_dlc", { dlc: dlc.name })
      : null;
  const clusterSystems = without.includes("cluster_systems") ? t(CLUSTER_SYSTEMS) : null;
  return { lines, unique, storyKept, missingDlc, clusterSystems };
}

/** The tags the row of a special system carries. */
export interface SpecialMarks {
  /** The galaxy holds as many as the game places, or any of one with no limit, or has its event chain. */
  inGalaxy: boolean;
  /** The layout's DLC: a tag when the save has it, a lock when it doesn't. */
  dlc: "tag" | "lock" | null;
}

/**
 * The marks of a layout or a cluster and its `summary`. Its DLC is a tag where the document has no
 * DLC to check it against: the `script` kind of add.
 */
export function specialMarks(
  pick: { in_galaxy: number; dlc: DlcNeed | null },
  { max_instances: cap, story_kept }: PickSummary,
  how: LayoutAdd["kind"] = "built",
): SpecialMarks {
  return {
    inGalaxy: pick.in_galaxy >= (cap ?? 1) || (story_kept ?? null) !== null,
    dlc: pick.dlc === null ? null : pick.dlc.met || how === "script" ? "tag" : "lock",
  };
}
