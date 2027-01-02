import type { ExportReport } from "../../generated/ExportReport";
import type { PaintModView } from "../../generated/PaintModView";

/** The report of an export that carried everything over; a test adds what it left out. */
export function exportReport(over: Partial<ExportReport> = {}): ExportReport {
  return {
    seats: 17,
    home_initializers: [],
    dropped: { wormhole_pairs: 0, gateways: 0, lgates: 0 },
    by_category: [
      { category: "home", systems: 17 },
      { category: "generic", systems: 774 },
    ],
    sources: [],
    fallen_empire_zones: 0,
    fallen_empires: [],
    player_seat: null,
    player_seat_kind: null,
    omitted: [],
    setup_from_save: false,
    ...over,
  };
}

/** The one `PaintModView` builder: the mod installed, enabled, with its submod beside it. */
export function paintModView(over: Partial<PaintModView> = {}): PaintModView {
  return {
    scenarios_dir: "C:/mods/pag/map/setup_scenarios",
    enabled: true,
    reserved_spawns: true,
    ...over,
  };
}
