/**
 * An empire's ethics and civics: what a pick of an ethic changes, why a civic is inactive, and the
 * rows of the pickers that add one.
 */
import type { CivicFit } from "../../generated/CivicFit";
import type { CivicReason } from "../../generated/CivicReason";
import type { CivicView } from "../../generated/CivicView";
import type { EthicView } from "../../generated/EthicView";
import type { GovernmentView } from "../../generated/GovernmentView";
import {
  byLabel,
  messageChip,
  pickerSections,
  searchText,
  type ChipItem,
  type PickerSection,
  type PickRow,
} from "../details/picker";
import { t } from "../i18n";
import { listed, titleCase } from "../text";

/** The ethics or civics the install defines, by key. */
export type Definitions<T> = ReadonlyMap<string, T>;

/** The words of an ethic's, authority's, civic's or origin's `key`, for when nothing defines it. */
export function governmentLabel(key: string): string {
  return titleCase(key.replace(/^(ethic|auth|civic|origin)_/, "").split("_"));
}

/** What `ethics` cost together; `null` when the install doesn't define one of them. */
export function ethicCost(ethics: readonly string[], defs: Definitions<EthicView>): number | null {
  const costs = ethics.map((key) => defs.get(key)?.cost);
  return costs.reduce<number | null>(
    (sum, cost) => (sum === null || cost === undefined ? null : sum + cost),
    0,
  );
}

/** What picking an ethic makes of an empire's. */
export interface EthicChange {
  ethics: string[];
  /**
   * The ethic it takes the place of: the one on the same axis, or an empire's only one where the
   * points have no room for both; `null` for none.
   */
  replaces: string | null;
  /** The points it would take, where that is more than the empire has; `null` where it fits. */
  over: number | null;
}

/** What picking `ethic` makes of `held`, the ethics of an empire with `points` to spend. */
export function pickEthic(
  held: readonly string[],
  ethic: EthicView,
  defs: Definitions<EthicView>,
  points: number,
): EthicChange {
  const now = ethicCost(held, defs) ?? 0;
  const sameAxis = held.findIndex((key) => defs.get(key)?.axis === ethic.axis);
  // An empire's only ethic can't be removed first, so it makes room for the pick.
  const crowded = held.length === 1 && now + ethic.cost > points;
  const at = sameAxis === -1 && crowded ? 0 : sameAxis;
  const ethics =
    at === -1 ? [...held, ethic.key] : held.map((key, i) => (i === at ? ethic.key : key));
  const cost = ethicCost(ethics, defs) ?? 0;
  return {
    ethics,
    replaces: at === -1 ? null : held[at],
    over: cost > points && cost > now ? cost : null,
  };
}

/** How many things a civic can need one of before its row only counts them. */
const NEEDS_NAMED = 3;

/** What the civic `own` needs one of, itself left out; `brief` counts a long list. */
function needsLine(needs: readonly string[], own: string, brief: boolean): string | null {
  const names = needs.filter((name) => name !== own);
  if (names.length === 0) return null;
  if (names.length === 1) return t("entity.civics.needs", { name: names[0] });
  return brief && names.length > NEEDS_NAMED
    ? t("entity.civics.needs_one_of_count", { count: names.length })
    : t("entity.civics.needs_one_of", { names: listed(names, "comma") });
}

/** Why the civic called `own` doesn't fit an empire, a sentence each; `brief` for its row. */
export function reasonLines(reasons: readonly CivicReason[], own: string, brief = false): string[] {
  const lines = reasons.map((reason) => {
    switch (reason.kind) {
      case "needs":
        return needsLine(reason.names, own, brief);
      case "excludes":
        return t("entity.civics.excludes", { names: listed(reason.names, "and") });
      case "rule":
        return reason.text;
      case "nomads_only":
        return t("entity.civics.nomads_only");
      case "no_nomads":
        return t("entity.civics.no_nomads");
      case "other_countries":
        return t("entity.civics.other_countries");
    }
  });
  return lines.filter((line) => line !== null);
}

/** An ethic the Add ethic picker offers. */
export interface EthicPickRow extends PickRow {
  def: EthicView;
  /** What it costs, and the ethic it replaces. */
  line: string;
  /** Why it can't be picked now; `null` when it can. */
  refusal: string | null;
}

/**
 * The ethics `view`'s empire can take, by name and the regular ones first. Its own are left out,
 * and so is the gestalt consciousness, which changes what kind of empire it is.
 */
export function ethicPickRows(view: GovernmentView, defs: Definitions<EthicView>): EthicPickRow[] {
  const { ethics: held } = view.held;
  const rows = [...defs.values()]
    .filter((def) => !def.gestalt && !held.includes(def.key))
    .map((def): EthicPickRow => {
      const { replaces, over } = pickEthic(held, def, defs, view.ethic_points);
      const replaced = replaces === null ? null : (defs.get(replaces)?.name ?? null);
      return {
        def,
        label: def.name,
        usual: def.source === null,
        search: searchText([def.name, def.key]),
        line:
          replaced === null
            ? t("entity.ethics.cost", { n: def.cost })
            : t("entity.ethics.cost_and_replaces", { n: def.cost, name: replaced }),
        refusal:
          over === null
            ? null
            : t("entity.ethics.over", {
                cost: String(over),
                points: String(view.ethic_points),
              }),
      };
    });
  return byLabel(rows).sort((a, b) => a.def.cost - b.def.cost);
}

/** The rows `query` leaves, in one list. */
export function ethicPickSections(
  rows: readonly EthicPickRow[],
  query: string,
): PickerSection<EthicPickRow>[] {
  const words = query.trim().toLowerCase();
  const matching = rows.filter((row) => row.search.includes(words));
  return matching.length === 0 ? [] : [{ title: "", rows: matching }];
}

/** The Add civic picker's chips. */
export type CivicChip = "All" | "Usual" | "Corporate" | "Gestalt";

export const CIVIC_CHIPS: readonly ChipItem<CivicChip>[] = [
  messageChip("All", "details.picker.chip_all"),
  messageChip("Usual", "entity.civic_picker.chip_fits"),
  messageChip("Corporate", "entity.civic_picker.chip_corporate"),
  messageChip("Gestalt", "entity.civic_picker.chip_gestalt"),
];

/** A civic the Add civic picker offers. */
export interface CivicPickRow extends PickRow {
  def: CivicView;
  fit: CivicFit;
  /** Why it would be inactive, a sentence each; empty where it would not. */
  reasons: string[];
  /** The same as its row says them. */
  brief: string[];
  /** The empire has it. */
  held: boolean;
}

/** Every civic `view` judges for its empire, by name. */
export function civicPickRows(view: GovernmentView, defs: Definitions<CivicView>): CivicPickRow[] {
  const rows = view.civics.flatMap(({ civic, fit, reasons }): CivicPickRow[] => {
    const def = defs.get(civic);
    if (def === undefined) return [];
    return [
      {
        def,
        fit,
        reasons: reasonLines(reasons, def.name),
        brief: reasonLines(reasons, def.name, true),
        held: view.held.civics.includes(civic),
        label: def.name,
        usual: fit === "fits",
        search: searchText([def.name, def.key, ...def.effects]),
      },
    ];
  });
  return byLabel(rows);
}

/**
 * The rows `chip` and `query` leave: under All, those that fit the empire, then those nobody can
 * tell of, then those that would be inactive; under any other chip, one list.
 */
export function civicPickSections(
  rows: readonly CivicPickRow[],
  chip: CivicChip,
  query: string,
): PickerSection<CivicPickRow>[] {
  const inChip = (row: CivicPickRow) =>
    chip === "Corporate" ? row.def.corporate : row.def.gestalt;
  const sections = pickerSections(rows, chip, query, inChip, "");
  if (chip !== "All") return sections;
  const left = sections.flatMap((section) => section.rows);
  const titles: readonly (readonly [CivicFit, string])[] = [
    ["fits", t("entity.civic_picker.fits_title")],
    ["unknown", t("entity.civic_picker.unknown_title")],
    ["fails", t("entity.civic_picker.fails_title")],
  ];
  return titles
    .map(([fit, title]) => ({ title, rows: left.filter((row) => row.fit === fit) }))
    .filter((section) => section.rows.length > 0);
}
