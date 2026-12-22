/** An empire's leaders: what their rows and their page say, and the ops a change sends. */
import type { CouncilPositionView } from "../generated/CouncilPositionView";
import type { LeaderClassView } from "../generated/LeaderClassView";
import type { LeaderPosting } from "../generated/LeaderPosting";
import type { LeaderTierView } from "../generated/LeaderTierView";
import type { LeaderTraitKind } from "../generated/LeaderTraitKind";
import type { LeaderView } from "../generated/LeaderView";
import type { Op } from "../generated/Op";
import { t, type MessageKey } from "./i18n";
import { displayTemplate, leaderName, readableKey } from "./names";

/** The highest level the base game gives a leader; it loads one past it. */
export const TOP_LEVEL = 10;

const ENVOY = "envoy";

/** What the game data says of leaders. */
export interface LeaderData {
  /** Whether game data is loaded, so a ship's or a planet's name can be read. */
  ready: boolean;
  classes: ReadonlyMap<string, LeaderClassView>;
  seats: ReadonlyMap<string, CouncilPositionView>;
}

export function isEnvoy(leader: LeaderView): boolean {
  return leader.class === ENVOY;
}

export function leaderClassName(leader: LeaderView, { classes }: LeaderData): string {
  return classes.get(leader.class)?.name ?? readableKey(leader.class);
}

/** The office a leader holds, ruler before heir before a council seat; `null` for none. */
export function leaderOffice(leader: LeaderView, { seats }: LeaderData): string | null {
  if (leader.ruler) return t("entity.leader.ruler");
  if (leader.heir) return t("entity.leader.heir");
  if (leader.council_seat === null) return null;
  return seats.get(leader.council_seat)?.name ?? readableKey(leader.council_seat);
}

/** What the save calls each kind of posting, for one whose own name it doesn't give. */
const POSTINGS: ReadonlyMap<string, MessageKey> = new Map([
  ["ship", "entity.leader.posting.ship"],
  ["planet", "entity.leader.posting.planet"],
  ["army", "entity.leader.posting.army"],
  ["empire", "entity.leader.posting.empire"],
  ["federation", "entity.leader.posting.federation"],
  ["galactic_community", "entity.leader.posting.galactic_community"],
  ["first_contact_system", "entity.leader.posting.first_contact"],
  ["spy_network", "entity.leader.posting.spy_network"],
  ["sector", "entity.leader.posting.sector"],
  ["tech", "entity.leader.posting.research"],
]);

function postingName({ kind, name }: LeaderPosting, ready: boolean): string {
  const named = ready && name !== null ? displayTemplate(name) : "";
  if (named !== "") return named;
  const words = POSTINGS.get(kind);
  return words === undefined ? readableKey(kind) : t(words);
}

/** Where a leader is posted: the ship, planet, army or empire by name, or what kind of posting. */
export function leaderPosting(leader: LeaderView, { ready }: LeaderData): string {
  return leader.posting === null
    ? t("entity.leader.no_posting")
    : postingName(leader.posting, ready);
}

/** A leader's row under their name: their office and their posting, whichever they have. */
export function leaderRole(leader: LeaderView, data: LeaderData): string {
  const office = leaderOffice(leader, data);
  if (office === null) return leaderPosting(leader, data);
  if (leader.posting === null) return office;
  return t("entity.leader.office_and_posting", { office, posting: leaderPosting(leader, data) });
}

/** A leader's level and age, at the end of their row; an envoy's age alone. */
export function leaderStanding(leader: LeaderView): string {
  const age = String(leader.age);
  return isEnvoy(leader)
    ? t("entity.leaders.age", { age })
    : t("entity.leaders.level_and_age", { level: String(leader.level), age });
}

/** The leaders `query` leaves, by their name, class, office or posting. */
export function matchingLeaders(
  leaders: readonly LeaderView[],
  query: string,
  data: LeaderData,
): readonly LeaderView[] {
  const needle = query.trim().toLowerCase();
  if (needle === "") return leaders;
  return leaders.filter((leader) =>
    [leaderName(leader), leaderClassName(leader, data), leaderRole(leader, data)].some((text) =>
      text.toLowerCase().includes(needle),
    ),
  );
}

/**
 * The texture key of what stands behind a leader's name on their page: the first their flags bring,
 * as a legendary paragon's do, else a ruler's, else their class's.
 */
export function leaderBackdrop(leader: LeaderView, { classes }: LeaderData): string | null {
  const view = classes.get(leader.class);
  if (view === undefined) return null;
  const flagged = view.flag_backgrounds.find(({ flag }) => leader.flags.includes(flag));
  if (flagged !== undefined) return flagged.background;
  return (leader.ruler ? view.ruler_background : null) ?? view.background;
}

/** A leader's tier, and whether it is above the first of `tiers`, a new leader's. */
export function leaderTier(
  leader: LeaderView,
  tiers: readonly LeaderTierView[],
): { view: LeaderTierView; raised: boolean } | null {
  const at = tiers.findIndex((tier) => tier.key === leader.tier);
  return at < 0 ? null : { view: tiers[at], raised: at > 0 };
}

export const TRAIT_KINDS: Readonly<Record<LeaderTraitKind, MessageKey>> = {
  basic: "entity.leader.trait.basic",
  veteran: "entity.leader.trait.veteran",
  subclass: "entity.leader.trait.subclass",
  destiny: "entity.leader.trait.destiny",
  negative: "entity.leader.trait.negative",
};

/** A trait's name for when the game data doesn't define it: its key's words. */
export function traitWords(key: string): string {
  return readableKey(key.replace(/^(leader_)?trait_/, ""));
}

/** The op that renames a leader; `null` for no name, or the one they have. */
export function renameLeaderOp(leader: LeaderView, typed: string): Op | null {
  const name = typed.trim();
  if (name === "" || name === leaderName(leader)) return null;
  return { type: "RenameLeader", leader: leader.id, name };
}

/** Whether `typed` is a whole number other than the `current` one. */
function changes(typed: number, current: number): boolean {
  return Number.isInteger(typed) && typed >= 0 && typed !== current;
}

export function setLeaderLevelOp(leader: LeaderView, level: number): Op | null {
  return changes(level, leader.level) ? { type: "SetLeaderLevel", leader: leader.id, level } : null;
}

export function setLeaderAgeOp(leader: LeaderView, age: number): Op | null {
  return changes(age, leader.age) ? { type: "SetLeaderAge", leader: leader.id, age } : null;
}
