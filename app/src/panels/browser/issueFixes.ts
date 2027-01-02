import type { MessageKey } from "../../lib/i18n";
import type { AppIssue, AppIssueCode } from "../../lib/issues";
import { joinIslands } from "../../store/editor/brushEdits";
import {
  dropDanglingFeLinks,
  resetFeLinks,
  useFeZoneFitStore,
} from "../../store/editor/feZoneEdits";
import { updateEmpireCounts } from "../../store/editor/headerEdits";
import { addMarauderBases } from "../../store/editor/marauderEdits";
import { renumberWormholePair } from "../../store/editor/wormholeEdits";
import { openReservedSpawnsWorkshop } from "../paintMod";

/** A button that fixes an issue, handed the issue's systems in order. */
interface IssueFix {
  label: MessageKey;
  /** How many systems the issue has to name for the fix to have what it works on. */
  systems: 0 | 1 | 2;
  /** What the open document has to allow. */
  needs?: "wormhole_pairs";
  run(first: number, second: number): unknown;
}

/** The fix each kind of issue offers, null for one with nothing but the jump. */
const FIXES: Record<AppIssueCode, IssueFix | null> = {
  lane_asymmetric: null,
  lane_endpoint_missing: null,
  lane_self: null,
  lane_duplicate: null,
  system_isolated: null,
  out_of_bounds: null,
  disconnected: { label: "browser.issues.fix_join_islands", systems: 0, run: () => joinIslands() },
  nebula_membership: null,
  coordinate_transform: null,
  position_range: null,
  position_unread: null,
  duplicate_system_effect: null,
  export_dropped: null,
  home_initializer: null,
  fe_zone_blocked: null,
  fe_zone_overlap: null,
  fe_zone_off_map: null,
  fe_zone_no_automatic: {
    label: "browser.issues.fix_fit_zones",
    systems: 0,
    run: () => useFeZoneFitStore.getState().ask(),
  },
  fe_link_isolated: {
    label: "browser.issues.fix_nearest",
    systems: 1,
    run: (system) => resetFeLinks(system),
  },
  fe_link_dangling: {
    label: "browser.issues.fix_unlink",
    systems: 1,
    run: (system) => dropDanglingFeLinks(system),
  },
  fe_link_shared: null,
  fe_link_far: null,
  header_empire_count: {
    label: "browser.issues.fix_update_counts",
    systems: 0,
    run: () => updateEmpireCounts(),
  },
  seat_letter_duplicate: null,
  player_seat_duplicate: null,
  l_cluster_system: null,
  scenario_name_duplicate: null,
  reserved_spawns_missing: {
    label: "browser.issues.fix_subscribe",
    systems: 0,
    run: () => openReservedSpawnsWorkshop(),
  },
  galaxy_size_exceeded: null,
  initializer_over_limit: null,
  marauder_home_duplicate: null,
  marauder_base_orphan: null,
  marauder_bases_missing: {
    label: "browser.issues.fix_add_outposts",
    systems: 1,
    run: (system) => addMarauderBases(system),
  },
  marauder_near_seat: null,
  rolled_near_seat: null,
  bodies_overlap: null,
  bypass_slot_shared: {
    label: "browser.issues.fix_renumber",
    systems: 2,
    needs: "wormhole_pairs",
    run: (first, second) => renumberWormholePair(first, second),
  },
  megastructure_away_from_planet: null,
  reference_broken: null,
  reference_mismatch: null,
  entry_skipped: null,
};

/** The button `issue` offers and what pressing it does in a document that allows what `can` says; null for none. */
export function fixFor(
  issue: AppIssue,
  can: Record<NonNullable<IssueFix["needs"]>, boolean>,
): { label: MessageKey; run(): unknown } | null {
  const fix = FIXES[issue.code];
  if (fix === null || issue.systems.length < fix.systems) return null;
  if (fix.needs !== undefined && !can[fix.needs]) return null;
  const [first, second] = issue.systems;
  return { label: fix.label, run: () => fix.run(first, second) };
}
