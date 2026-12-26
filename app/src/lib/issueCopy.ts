import { t, type MessageKey } from "./i18n";
import type { AppIssueCode } from "./issues";

/** What the Issues tab says about one kind of finding, in a player's words. */
export interface IssueCopy {
  /** What it is, in a player's words. Sentence case, no jargon, no code names. */
  title: string;
  /** What it costs in-game. One or two sentences. */
  why: string;
  /** How to put it right, in the editor where that is possible. One or two sentences. */
  fix: string;
  /** Whether the validator's own message adds specifics worth showing on the row. */
  detail: boolean;
}

/** The messages behind one kind of finding: what `IssueCopy` says, by key. */
interface IssueKeys {
  title: MessageKey;
  why: MessageKey;
  fix: MessageKey;
  detail: boolean;
}

const COPY: Record<AppIssueCode, IssueKeys> = {
  lane_asymmetric: {
    title: "issues.lane_asymmetric.title",
    why: "issues.lane_asymmetric.why",
    fix: "issues.lane_asymmetric.fix",
    detail: false,
  },
  lane_endpoint_missing: {
    title: "issues.lane_endpoint_missing.title",
    why: "issues.lane_endpoint_missing.why",
    fix: "issues.lane_endpoint_missing.fix",
    detail: false,
  },
  lane_self: {
    title: "issues.lane_self.title",
    why: "issues.lane_self.why",
    fix: "issues.lane_self.fix",
    detail: false,
  },
  lane_duplicate: {
    title: "issues.lane_duplicate.title",
    why: "issues.lane_duplicate.why",
    fix: "issues.lane_duplicate.fix",
    detail: false,
  },
  system_isolated: {
    title: "issues.system_isolated.title",
    why: "issues.system_isolated.why",
    fix: "issues.system_isolated.fix",
    detail: false,
  },
  out_of_bounds: {
    title: "issues.out_of_bounds.title",
    why: "issues.out_of_bounds.why",
    fix: "issues.out_of_bounds.fix",
    detail: true,
  },
  disconnected: {
    title: "issues.disconnected.title",
    why: "issues.disconnected.why",
    fix: "issues.disconnected.fix",
    detail: true,
  },
  nebula_membership: {
    title: "issues.nebula_membership.title",
    why: "issues.nebula_membership.why",
    fix: "issues.nebula_membership.fix",
    detail: true,
  },
  coordinate_transform: {
    title: "issues.coordinate_transform.title",
    why: "issues.coordinate_transform.why",
    fix: "issues.coordinate_transform.fix",
    detail: false,
  },
  position_range: {
    title: "issues.position_range.title",
    why: "issues.position_range.why",
    fix: "issues.position_range.fix",
    detail: false,
  },
  position_unread: {
    title: "issues.position_unread.title",
    why: "issues.position_unread.why",
    fix: "issues.position_unread.fix",
    detail: true,
  },
  duplicate_system_effect: {
    title: "issues.duplicate_system_effect.title",
    why: "issues.duplicate_system_effect.why",
    fix: "issues.duplicate_system_effect.fix",
    detail: false,
  },
  export_dropped: {
    title: "issues.export_dropped.title",
    why: "issues.export_dropped.why",
    fix: "issues.export_dropped.fix",
    detail: true,
  },
  home_initializer: {
    title: "issues.home_initializer.title",
    why: "issues.home_initializer.why",
    fix: "issues.home_initializer.fix",
    detail: true,
  },
  fe_zone_blocked: {
    title: "issues.fe_zone_blocked.title",
    why: "issues.fe_zone_blocked.why",
    fix: "issues.fe_zone_blocked.fix",
    detail: false,
  },
  fe_zone_overlap: {
    title: "issues.fe_zone_overlap.title",
    why: "issues.fe_zone_overlap.why",
    fix: "issues.fe_zone_overlap.fix",
    detail: false,
  },
  fe_zone_off_map: {
    title: "issues.fe_zone_off_map.title",
    why: "issues.fe_zone_off_map.why",
    fix: "issues.fe_zone_off_map.fix",
    detail: false,
  },
  fe_zone_no_automatic: {
    title: "issues.fe_zone_no_automatic.title",
    why: "issues.fe_zone_no_automatic.why",
    fix: "issues.fe_zone_no_automatic.fix",
    detail: false,
  },
  fe_link_isolated: {
    title: "issues.fe_link_isolated.title",
    why: "issues.fe_link_isolated.why",
    fix: "issues.fe_link_isolated.fix",
    detail: false,
  },
  fe_link_dangling: {
    title: "issues.fe_link_dangling.title",
    why: "issues.fe_link_dangling.why",
    fix: "issues.fe_link_dangling.fix",
    detail: false,
  },
  fe_link_shared: {
    title: "issues.fe_link_shared.title",
    why: "issues.fe_link_shared.why",
    fix: "issues.fe_link_shared.fix",
    detail: false,
  },
  fe_link_far: {
    title: "issues.fe_link_far.title",
    why: "issues.fe_link_far.why",
    fix: "issues.fe_link_far.fix",
    detail: true,
  },
  header_empire_count: {
    title: "issues.header_empire_count.title",
    why: "issues.header_empire_count.why",
    fix: "issues.header_empire_count.fix",
    detail: true,
  },
  seat_letter_duplicate: {
    title: "issues.seat_letter_duplicate.title",
    why: "issues.seat_letter_duplicate.why",
    fix: "issues.seat_letter_duplicate.fix",
    detail: true,
  },
  player_seat_duplicate: {
    title: "issues.player_seat_duplicate.title",
    why: "issues.player_seat_duplicate.why",
    fix: "issues.player_seat_duplicate.fix",
    detail: false,
  },
  l_cluster_system: {
    title: "issues.l_cluster_system.title",
    why: "issues.l_cluster_system.why",
    fix: "issues.l_cluster_system.fix",
    detail: false,
  },
  scenario_name_duplicate: {
    title: "issues.scenario_name_duplicate.title",
    why: "issues.scenario_name_duplicate.why",
    fix: "issues.scenario_name_duplicate.fix",
    detail: true,
  },
  reserved_spawns_missing: {
    title: "issues.reserved_spawns_missing.title",
    why: "issues.reserved_spawns_missing.why",
    fix: "issues.reserved_spawns_missing.fix",
    detail: false,
  },
  galaxy_size_exceeded: {
    title: "issues.galaxy_size_exceeded.title",
    why: "issues.galaxy_size_exceeded.why",
    fix: "issues.galaxy_size_exceeded.fix",
    detail: true,
  },
  initializer_over_limit: {
    title: "issues.initializer_over_limit.title",
    why: "issues.initializer_over_limit.why",
    fix: "issues.initializer_over_limit.fix",
    detail: false,
  },
  marauder_home_duplicate: {
    title: "issues.marauder_home_duplicate.title",
    why: "issues.marauder_home_duplicate.why",
    fix: "issues.marauder_home_duplicate.fix",
    detail: false,
  },
  marauder_base_orphan: {
    title: "issues.marauder_base_orphan.title",
    why: "issues.marauder_base_orphan.why",
    fix: "issues.marauder_base_orphan.fix",
    detail: false,
  },
  marauder_bases_missing: {
    title: "issues.marauder_bases_missing.title",
    why: "issues.marauder_bases_missing.why",
    fix: "issues.marauder_bases_missing.fix",
    detail: true,
  },
  marauder_near_seat: {
    title: "issues.marauder_near_seat.title",
    why: "issues.marauder_near_seat.why",
    fix: "issues.marauder_near_seat.fix",
    detail: true,
  },
  rolled_near_seat: {
    title: "issues.rolled_near_seat.title",
    why: "issues.rolled_near_seat.why",
    fix: "issues.rolled_near_seat.fix",
    detail: false,
  },
  bodies_overlap: {
    title: "issues.bodies_overlap.title",
    why: "issues.bodies_overlap.why",
    fix: "issues.bodies_overlap.fix",
    detail: true,
  },
  bypass_slot_shared: {
    title: "issues.bypass_slot_shared.title",
    why: "issues.bypass_slot_shared.why",
    fix: "issues.bypass_slot_shared.fix",
    detail: true,
  },
  megastructure_away_from_planet: {
    title: "issues.megastructure_away_from_planet.title",
    why: "issues.megastructure_away_from_planet.why",
    fix: "issues.megastructure_away_from_planet.fix",
    detail: true,
  },
  reference_broken: {
    title: "issues.reference_broken.title",
    why: "issues.reference_broken.why",
    fix: "issues.reference_broken.fix",
    detail: true,
  },
  reference_mismatch: {
    title: "issues.reference_mismatch.title",
    why: "issues.reference_mismatch.why",
    fix: "issues.reference_mismatch.fix",
    detail: true,
  },
  entry_skipped: {
    title: "issues.entry_skipped.title",
    why: "issues.entry_skipped.why",
    fix: "issues.entry_skipped.fix",
    detail: true,
  },
};

export const ISSUE_CODES = Object.keys(COPY) as AppIssueCode[];

/** Everything the panel and the map tooltip say about one kind of finding, in the language shown. */
export function issueCopy(code: AppIssueCode): IssueCopy {
  const keys = COPY[code];
  return { title: t(keys.title), why: t(keys.why), fix: t(keys.fix), detail: keys.detail };
}

export function issueTitle(code: AppIssueCode): string {
  return t(COPY[code].title);
}
