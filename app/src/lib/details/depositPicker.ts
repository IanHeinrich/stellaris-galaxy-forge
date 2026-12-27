/**
 * The picker of deposits and blockers: one row per deposit family, the chips that narrow the rows to
 * a category, and the search that narrows them further.
 */
import type { DepositCategory } from "../../generated/DepositCategory";
import type { DepositChoice } from "../../generated/DepositChoice";
import type { DepositTypeView } from "../../generated/DepositTypeView";
import {
  byLabel,
  chipLabel,
  COMMON_CHIPS,
  EVERYTHING_ELSE,
  messageChip,
  pickerSections,
  searchText,
  type ChipItem,
  type ChipMenu,
  type CommonChip,
  type PickerSection,
} from "./picker";
import { plainGameText } from "../gameText";
import { t } from "../i18n";
import { formatAmount } from "./resources";
import { effectText } from "./planetEdits";

/**
 * A chip that narrows the rows: every row, the rows the roll could place here, one category, or a
 * blocker's own, the techs that clear one as `tech:<key>`.
 */
export type DepositChip =
  CommonChip | DepositCategory | "NoTech" | "Uncleared" | "SpecialBlockers" | `tech:${string}`;

/** The chips every list of deposits has, in order, each with its label. */
const CATEGORY_CHIPS: readonly ChipItem<DepositChip>[] = [
  ...COMMON_CHIPS,
  messageChip("Energy", "details.deposit.chip_energy"),
  messageChip("Minerals", "details.deposit.chip_minerals"),
  messageChip("Food", "details.deposit.chip_food"),
  messageChip("Research", "details.deposit.chip_research"),
  messageChip("Strategic", "details.deposit.chip_strategic"),
  messageChip("Features", "details.deposit.chip_features"),
  messageChip("Special", "details.deposit.chip_special"),
];

/** One deposit type a row adds: its key, and the amount its button shows in a family. */
export interface DepositAmount {
  key: string;
  amount: number | null;
  /** Its button's hover text: what this type gives, then its own description when it has one. */
  title: string;
}

/** One row: a family of types that differ only in amount, or one type of its own. */
export interface DepositRow {
  family: string;
  /** The type the row's art, name and effects are read from: its first. */
  view: DepositTypeView | undefined;
  label: string;
  /**
   * What it gives, a line each: "Energy per month", or "+2 Minerals" and "Blocks 1 district";
   * empty for a type that gives nothing.
   */
  effects: string[];
  /**
   * Its first type's localised description, for the row's hover text; `null` for a family,
   * whose types each describe themselves on their own button.
   */
  description: string | null;
  /** Its first type's category that is not Special, else Special. */
  category: DepositCategory;
  /**
   * A type no roll places, or a blocker that does more, or other, than take away districts of every
   * kind.
   */
  special: boolean;
  /**
   * For a blocker, the techs clearing it needs, by key and name: empty when it needs none, `null`
   * when it cannot be cleared. `null` for any other type.
   */
  clearedBy: { key: string; name: string }[] | null;
  /** The roll could place one of its types here. */
  usual: boolean;
  /** Its types, smallest amount first. */
  amounts: DepositAmount[];
  /** How many planets an add reaches where several are selected; `null` for one. */
  planets: number | null;
  /** What the search matches, lower case: name, resources, effects and category. */
  search: string;
}

function signed(n: number): string {
  return n > 0 ? `+${formatAmount(n)}` : formatAmount(n);
}

/** `Energy Credits and Minerals`: the names of the resources a type yields. */
function yieldNames(names: readonly string[]): string {
  return names.reduce((all, name) => t("details.deposit.and", { first: all, second: name }));
}

/**
 * What a type is called: the resources an orbital deposit yields, whose own name is only its
 * amount ("+10"), or else its localised name, or its key without a view.
 */
function typeLabel(key: string, view: DepositTypeView | undefined): string {
  if (view === undefined) return key;
  if (view.yields.length > 0) return yieldNames(view.yields.map((y) => y.name));
  return plainGameText(view.name) || key;
}

/**
 * `text`, markup kept, when it describes a type; `null` when it is empty or only an amount ("+1",
 * "£energy£ +5" reads as "+5"), as an orbital deposit's localisation is.
 */
export function describes(text: string | null): string | null {
  const trimmed = text?.trim() ?? "";
  const plain = plainGameText(trimmed);
  return plain === "" || /^[+-]?\d+(\.\d+)?$/.test(plain) ? null : trimmed;
}

/** What one type gives: each yield with its amount, then each effect. */
function typeEffects(view: DepositTypeView | undefined): string[] {
  if (view === undefined) return [];
  return [
    ...view.yields.map((y) => `${signed(y.amount)} ${y.name}`),
    ...view.effects.map(effectText),
  ];
}

/** What a family gives, whatever the amount picked: its resources per month. */
function familyEffects(view: DepositTypeView | undefined): string[] {
  if (view === undefined || view.yields.length === 0) return typeEffects(view);
  return [t("details.deposit.per_month", { names: yieldNames(view.yields.map((y) => y.name)) })];
}

/**
 * The offered types as rows, one per family, by name; a family's types by amount. `planets` counts
 * those an add reaches, where several are selected.
 */
export function depositRows(
  choices: readonly DepositChoice[],
  views: ReadonlyMap<string, DepositTypeView>,
  planets: number | null = null,
): DepositRow[] {
  const families = new Map<string, DepositChoice[]>();
  for (const choice of choices) {
    const members = families.get(choice.family);
    if (members === undefined) families.set(choice.family, [choice]);
    else members.push(choice);
  }
  const rows = [...families.entries()].map(([family, members]): DepositRow => {
    const sorted = [...members].sort((a, b) => (a.amount ?? 0) - (b.amount ?? 0));
    const first = sorted[0];
    const view = views.get(first.key);
    const label = typeLabel(first.key, view);
    const effects = sorted.length > 1 ? familyEffects(view) : typeEffects(view);
    const category = sorted.find((m) => m.category !== "Special")?.category ?? "Special";
    const blocker = category === "Blockers";
    return {
      family,
      view,
      label,
      effects,
      description: sorted.length > 1 ? null : describes(first.description),
      category,
      special: category === "Special" || (blocker && (first.event_only || !plainBlock(view))),
      clearedBy: blocker ? (view?.clearing?.techs ?? null) : null,
      usual: sorted.some((m) => m.usual),
      amounts: sorted.map((m) => {
        const amount = sorted.length > 1 ? m.amount : null;
        const own = describes(m.description);
        const gives = amount === null ? label : `${signed(amount)} ${label}`;
        return {
          key: m.key,
          amount,
          title:
            own === null
              ? gives
              : t("details.deposit.title_described", { gives, description: plainGameText(own) }),
        };
      }),
      planets,
      search: searchText([label, effects.join(", "), category]),
    };
  });
  return byLabel(rows);
}

/** Whether a blocker only takes away districts of every kind: "Blocks 1 district". */
function plainBlock(view: DepositTypeView | undefined): boolean {
  if (view === undefined) return true;
  const [effect, ...more] = view.effects;
  return (
    more.length === 0 &&
    view.yields.length === 0 &&
    effect?.key === "planet_max_districts_add" &&
    effect.value < 0
  );
}

const isBlocker = (row: DepositRow) => row.category === "Blockers";

/** The headings the blockers' chips stand under: every blocker by kind, then the techs that clear them. */
const BLOCKERS: ChipMenu<DepositChip> = {
  label: "details.deposit.blockers",
  any: messageChip("All", "details.picker.chip_all"),
};
const CLEARED_BY: ChipMenu<DepositChip> = {
  label: "details.deposit.cleared_by",
  any: messageChip("All", "details.deposit.any_technology"),
};

/**
 * The chips for `rows`: the categories, then where some row is a blocker, All blockers and No tech
 * needed, Can't be cleared and Special where a blocker is so, and one per tech that clears a blocker
 * by its name.
 */
export function depositChips(rows: readonly DepositRow[]): ChipItem<DepositChip>[] {
  const blockers = rows.filter(isBlocker);
  if (blockers.length === 0) return [...CATEGORY_CHIPS];
  const techs = new Map<string, string>();
  for (const row of blockers) {
    for (const tech of row.clearedBy ?? []) techs.set(tech.key, tech.name);
  }
  const own = [
    messageChip<DepositChip>("Blockers", "details.deposit.all_blockers", BLOCKERS),
    messageChip<DepositChip>("NoTech", "details.deposit.no_tech", BLOCKERS),
    messageChip<DepositChip>("Uncleared", "details.deposit.uncleared", BLOCKERS),
    messageChip<DepositChip>("SpecialBlockers", "details.deposit.chip_special", BLOCKERS),
  ];
  return [
    ...CATEGORY_CHIPS,
    ...own.filter(({ chip }) => blockers.some((row) => kept(row, chip))),
    ...[...techs]
      .sort((a, b) => a[1].localeCompare(b[1]))
      .map(([key, name]): ChipItem<DepositChip> => ({
        chip: `tech:${key}`,
        text: name,
        menu: CLEARED_BY,
      })),
  ];
}

/** What kind of deposit `row` is, as its card says it. */
export function depositCategory({ category }: DepositRow): string {
  return category === "Blockers"
    ? t("details.deposit.blocker")
    : chipLabel(CATEGORY_CHIPS, category);
}

/** Whether `row` stays under `chip`, one of the deposit picker's own. */
function kept(row: DepositRow, chip: DepositChip): boolean {
  if (chip === "SpecialBlockers") return isBlocker(row) && row.special;
  if (chip === "NoTech") return row.clearedBy?.length === 0;
  if (chip === "Uncleared") return isBlocker(row) && row.clearedBy === null;
  if (chip.startsWith("tech:")) {
    const tech = chip.slice("tech:".length);
    return row.clearedBy?.some((each) => each.key === tech) === true;
  }
  return row.category === chip;
}

/**
 * The rows `chip` and `query` leave, as the list shows them: under All, the deposits the roll could
 * place here first, then every other, which keep their heading when none is usual, then the
 * blockers, the usual ones first.
 */
export function depositSections(
  rows: readonly DepositRow[],
  chip: DepositChip,
  query: string,
): PickerSection<DepositRow>[] {
  const sections = (of: readonly DepositRow[]) =>
    pickerSections(of, chip, query, kept, t(EVERYTHING_ELSE));
  if (chip !== "All" && chip !== "Usual") return sections(rows);
  const blockers = sections(rows.filter(isBlocker)).flatMap((section) => section.rows);
  return [
    ...sections(rows.filter((row) => !isBlocker(row))),
    ...(blockers.length === 0 ? [] : [{ title: t(BLOCKERS.label), rows: blockers }]),
  ];
}

/** The line that confirms an add: "Added +3 Energy", or "Added Rich Mountains". */
export function addedLine(row: DepositRow, amount: DepositAmount): string {
  return amount.amount === null
    ? t("details.deposit.added", { name: row.label })
    : t("details.deposit.added_amount", { amount: signed(amount.amount), name: row.label });
}

/** What a run of adds calls one of them: "+3 Energy", or "Rich Mountains". */
export function addedName(row: DepositRow, amount: DepositAmount): string {
  return amount.amount === null ? row.label : `${signed(amount.amount)} ${row.label}`;
}

const addTo = (count: number) => t("entity.modifier_picker.add_to_count", { count });

/** An amount button's text, for one planet or the `planets` it adds to. */
export function amountText(amount: DepositAmount, planets: number | null = null): string {
  if (amount.amount !== null) return signed(amount.amount);
  return planets === null ? t("details.deposit.add") : addTo(planets);
}

/** An amount button's hover text: what it gives, and the `planets` it adds to where several are selected. */
export function amountTitle({ title }: DepositAmount, planets: number | null): string {
  return planets === null ? title : `${title} · ${addTo(planets)}`;
}
