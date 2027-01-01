/** An empire's leaders: what their rows and their page say, and the ops a change sends. */
import type { CouncilPositionView } from "../../generated/CouncilPositionView";
import type { LeaderClassView } from "../../generated/LeaderClassView";
import type { LeaderPosting } from "../../generated/LeaderPosting";
import type { LeaderTierView } from "../../generated/LeaderTierView";
import type { LeaderView } from "../../generated/LeaderView";
import type { Op } from "../../generated/Op";
import { formatLocale, t, type MessageKey } from "../i18n";
import { displayTemplate, leaderName, readableKey } from "../names";
import { listed, searchText } from "../text";

/** The class whose number Stellaris fixes for each empire, so one added or removed is undone. */
export const ENVOY = "envoy";

/** What the game data says of leaders. */
export interface LeaderData {
  /** Whether game data is loaded, so a ship's or a planet's name can be read. */
  ready: boolean;
  classes: ReadonlyMap<string, LeaderClassView>;
  seats: ReadonlyMap<string, CouncilPositionView>;
  /** Every tier a leader can be of, a new one's first. */
  tiers: readonly LeaderTierView[];
}

export function isEnvoy(leader: Pick<LeaderView, "class">): boolean {
  return leader.class === ENVOY;
}

/** The name of leader class `key`, or its key's words. */
export function classWords(key: string, classes: ReadonlyMap<string, LeaderClassView>): string {
  return classes.get(key)?.name ?? readableKey(key);
}

export function leaderClassName(
  leader: Pick<LeaderView, "class">,
  { classes }: Pick<LeaderData, "classes">,
): string {
  return classWords(leader.class, classes);
}

/** The tier of a leader above a new one's; `null` for any other, and for one the game data lacks. */
export function leaderRank(
  leader: Pick<LeaderView, "tier">,
  { tiers }: Pick<LeaderData, "tiers">,
): LeaderTierView | null {
  const at = tiers.findIndex((tier) => tier.key === leader.tier);
  return at > 0 ? tiers[at] : null;
}

/** A leader's class with their rank, as "Renowned Scientist", or their class alone. */
export function rankedClass(
  leader: Pick<LeaderView, "class" | "tier">,
  data: Pick<LeaderData, "classes" | "tiers">,
): string {
  const name = leaderClassName(leader, data);
  const rank = leaderRank(leader, data);
  return rank === null ? name : t("entity.leader.ranked_class", { rank: rank.rank, class: name });
}

/** How many of `leaders` are of each rank, the highest first; `null` where none has one. */
export function rankCounts(leaders: readonly LeaderView[], data: LeaderData): string | null {
  const ranks = leaders.flatMap((leader) => leaderRank(leader, data) ?? []);
  const counts = data.tiers
    .map((tier) => ({ tier, n: ranks.filter((rank) => rank === tier).length }))
    .filter(({ n }) => n > 0)
    .reverse()
    .map(({ tier, n }) =>
      t("entity.leaders.of_rank", { n, rank: tier.rank.toLocaleLowerCase(formatLocale()) }),
    );
  return counts.length === 0 ? null : listed(counts, "and");
}

/** The classes `leaders` are of, in the order met and envoys last, each by name with how many it has. */
export function classCounts(
  leaders: readonly LeaderView[],
  data: Pick<LeaderData, "classes">,
): { key: string; name: string; n: number }[] {
  const keys = [...new Set(leaders.map((leader) => leader.class))];
  return [...keys.filter((key) => key !== ENVOY), ...keys.filter((key) => key === ENVOY)].map(
    (key) => ({
      key,
      name: classWords(key, data.classes),
      n: leaders.filter((leader) => leader.class === key).length,
    }),
  );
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

/** The game's icon for each kind of posting. */
const POSTING_ICONS: ReadonlyMap<string, string> = new Map([
  ["ship", "sprite:GFX_text_fleet_size"],
  ["planet", "sprite:GFX_text_planet"],
  ["army", "sprite:GFX_text_army_power"],
  ["empire", "sprite:GFX_text_empire"],
  ["federation", "sprite:GFX_text_federation"],
  ["galactic_community", "sprite:GFX_text_diplo_weight"],
  ["first_contact_system", "sprite:GFX_text_firstcontact"],
  ["spy_network", "sprite:GFX_text_intel_encryption"],
  ["sector", "sprite:GFX_text_sector"],
  ["tech", "sprite:GFX_text_research"],
  ["ideology", "sprite:GFX_text_faction_supporters"],
]);

/** What kind of posting a leader has, by the game's icon and in words; `null` for none or one without an icon. */
export function postingKind({ posting }: LeaderView): { icon: string; name: string } | null {
  const icon = posting === null ? undefined : POSTING_ICONS.get(posting.kind);
  if (posting === null || icon === undefined) return null;
  const words = POSTINGS.get(posting.kind);
  return { icon, name: words === undefined ? readableKey(posting.kind) : t(words) };
}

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

/** The game's icon for a ruler's seat, which every government shares. */
const RULER_ICON = "sprite:GFX_icon_councilor_ruler";

/**
 * The seat a leader holds on the council with the game's icon for it; `null` for none. A save
 * names no seat for the ruler.
 */
export function councilSeat(
  leader: LeaderView,
  data: LeaderData,
): { name: string; icon: string } | null {
  const held = leader.council_seat === null ? undefined : data.seats.get(leader.council_seat);
  const icon = held?.icon ?? (leader.ruler && data.seats.size > 0 ? RULER_ICON : null);
  const name = leaderOffice(leader, data);
  return icon === null || name === null ? null : { name, icon };
}

/** Whether a leader sits on the empire's council, as its ruler does. */
export function onCouncil(leader: LeaderView): boolean {
  return leader.ruler || leader.council_seat !== null;
}

/** A leader's row under their name: their office and their posting, whichever they have. */
export function leaderRole(leader: LeaderView, data: LeaderData): string {
  const office = leaderOffice(leader, data);
  if (office === null) return leaderPosting(leader, data);
  if (leader.posting === null) return office;
  return t("entity.leader.office_and_posting", { office, posting: leaderPosting(leader, data) });
}

/** A leader's level and age, at the end of their row; an envoy's age alone. */
export function leaderStanding(leader: Pick<LeaderView, "class" | "level" | "age">): string {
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
  const needle = searchText(query.trim());
  if (needle === "") return leaders;
  return leaders.filter((leader) =>
    [leaderName(leader), rankedClass(leader, data), leaderRole(leader, data)].some((text) =>
      searchText(text).includes(needle),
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

/** Whether `level`, as typed, is one to give `leader`. */
export function changesLevel(leader: LeaderView, level: number): boolean {
  return changes(level, leader.level);
}

/**
 * What the page says of `leader`'s trait picks: how many wait, else that a raise brings none, where
 * `rolls` says the app can't roll one or the last raise, to level `raised` and no higher than the `top` one, brought none; `null` for
 * nothing to say.
 */
export function picksNote(
  leader: LeaderView,
  rolls: boolean,
  raised: number | null,
  top: number,
): string | null {
  if (leader.trait_picks > 0) return t("entity.leader.trait_picks", { n: leader.trait_picks });
  const none = raised === leader.level && raised <= top;
  return rolls && !none ? null : t("entity.leader.no_trait_picks");
}

export function setLeaderAgeOp(leader: LeaderView, age: number): Op | null {
  return changes(age, leader.age) ? { type: "SetLeaderAge", leader: leader.id, age } : null;
}

/** The tier of a leader the game gives no rank. */
const ORDINARY_TIER = "leader_tier_default";

/** The key and name of each rarity a leader can have, in the install's order; none without it. */
export function rarities(
  leader: LeaderView,
  { tiers }: Pick<LeaderData, "tiers">,
): { key: string; name: string; tier: LeaderTierView | null }[] {
  if (tiers.length === 0 || leader.tier === null) return [];
  const known = tiers.map((tier) => ({
    key: tier.key,
    name: tier.key === ORDINARY_TIER ? t("entity.leader.ordinary") : tier.rank,
    tier,
  }));
  if (tiers.some(({ key }) => key === leader.tier)) return known;
  return [...known, { key: leader.tier, name: readableKey(leader.tier), tier: null }];
}
