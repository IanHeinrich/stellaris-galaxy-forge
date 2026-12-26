import type { Category } from "../../generated/Category";
import type { ExportReport } from "../../generated/ExportReport";
import type { ScenarioProfile } from "../../generated/ScenarioProfile";
import { SEAT_START } from "../../generated/constants";
import { feKindLabel } from "../../lib/scenario/feZone";
import { msg, t, type MessageKey } from "../../lib/i18n";
import { listed } from "../../lib/text";

export const CATEGORY_LABELS: Record<Category, MessageKey> = {
  home: "file.export.category_home",
  fallen_empire: "file.export.category_fallen_empire",
  marauder: "file.export.category_marauder",
  ratling: "file.export.category_ratling",
  l_cluster: "file.export.category_l_cluster",
  guaranteed_colony: "file.export.category_guaranteed_colony",
  special: "file.export.category_special",
  generic: "file.export.category_generic",
};

const OMITTED: Record<Category, MessageKey> = {
  home: "file.export.omitted_home",
  fallen_empire: "file.export.omitted_fallen_empire",
  marauder: "file.export.omitted_marauder",
  ratling: "file.export.omitted_ratling",
  l_cluster: "file.export.omitted_l_cluster",
  guaranteed_colony: "file.export.omitted_guaranteed_colony",
  special: "file.export.omitted_special",
  generic: "file.export.omitted_generic",
};

/** A system's name for a sentence; `nameOf` is the galaxy's, falling back to the id. */
export type NameOf = (system: number) => string;

/**
 * `17 seats. Your capital, Sol, is the Sol seat: only the United Nations of Earth can start there,
 * and it will.` Any other empire's capital is a weighted 1st Player seat, all but certain.
 */
export function seatsSummary(report: ExportReport, nameOf: NameOf): string {
  const seats = msg("counts.seat", { n: report.seats });
  if (report.player_seat === null) return t("file.export.seats", { seats });
  const capital = nameOf(report.player_seat);
  if (report.player_seat_kind === "sol") return t("file.export.seats_sol", { seats, capital });
  return t("file.export.seats_first_player", { seats, capital });
}

/**
 * The fallen empires the export left out for the mod to rebuild, and where their zones landed;
 * null when the save had none or the profile keeps them.
 */
export function fallenEmpiresSummary(report: ExportReport): string | null {
  const empires = report.fallen_empires;
  if (empires.length === 0) return null;
  const kinds = listed(
    empires.map((fe) => feKindLabel(fe.kind)),
    "comma",
  );
  const leftOut = empires.reduce((sum, fe) => sum + fe.systems_left_out, 0);
  const added = empires.filter((fe) => fe.anchor !== null && fe.exact).length;
  const nearby = empires.filter((fe) => fe.anchor !== null && !fe.exact).length;
  const parts = [
    t("file.export.fe_zones", { n: empires.length, kinds }),
    t("file.export.fe_left_out", { n: leftOut }),
  ];
  if (added > 0) {
    parts.push(t("file.export.fe_added", { n: added }));
  }
  if (nearby > 0) parts.push(t("file.export.fe_nearby", { n: nearby }));
  for (const fe of empires) {
    if (fe.anchor === null) parts.push(t("file.export.fe_no_spot", { name: fe.name }));
    if (fe.links > 0) {
      parts.push(
        t("file.export.fe_linked", {
          name: fe.name,
          systems: msg("counts.system", { n: fe.links }),
        }),
      );
    }
  }
  return parts.join(" ");
}

/** One line per category the export left out: `9 L-Cluster systems left out: the game adds its own.` */
export function omittedLines(report: ExportReport): string[] {
  return report.omitted.map((count) => t(OMITTED[count.category], { n: count.systems }));
}

/** Where the header's counts come from; null when the export chose them itself. */
export function countsSummary(report: ExportReport): string | null {
  return report.setup_from_save ? t("file.export.counts_from_save") : null;
}

/** The seats whose initializer is not a generic start, as the export under `profile` left them and as it rewrote them. */
export function homeInitializerLines(
  report: ExportReport,
  nameOf: NameOf,
  profile: ScenarioProfile,
): { review: string; replaced: string[] } {
  const review = listed(
    report.home_initializers
      .filter((h) => !h.replaced)
      .map((h) =>
        t("file.export.home_review", { initializer: h.initializer, system: nameOf(h.system) }),
      ),
    "comma",
  );
  const replaced = report.home_initializers
    .filter((h) => h.replaced)
    .map((h) =>
      t("file.export.home_replaced", {
        system: nameOf(h.system),
        initializer: h.initializer,
        start: { key: SEAT_START[profile] },
      }),
    );
  return { review, replaced };
}
