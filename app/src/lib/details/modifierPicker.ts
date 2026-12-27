/**
 * The modifier picker on a planet's page: one row per modifier the game data offers, the chips
 * that narrow the rows to a category, the search that narrows them further, and how long an add
 * lasts.
 */
import type { ModifierCategory } from "../../generated/ModifierCategory";
import type { ModifierChoice } from "../../generated/ModifierChoice";
import { msg, t } from "../i18n";
import {
  byLabel,
  COMMON_CHIPS,
  messageChip,
  pickerSections,
  searchText,
  type ChipItem,
  type CommonChip,
  type PickerSection,
} from "./picker";

/** A chip above the rows: every row, the rows usual for the planet, or one category. */
export type ModifierChip = CommonChip | ModifierCategory;

export const MODIFIER_CHIPS: readonly ChipItem<ModifierChip>[] = [
  ...COMMON_CHIPS,
  messageChip("Feature", "details.modifier.chip_feature"),
  messageChip("Terraforming", "details.modifier.chip_terraforming"),
  messageChip("Positive", "details.modifier.chip_positive"),
  messageChip("Negative", "details.modifier.chip_negative"),
  messageChip("Other", "details.modifier.chip_other"),
];

/** The chips for a system's modifiers: All, then each category some row is filed under. */
export function systemModifierChips(
  rows: readonly ModifierPickRow[],
): readonly ChipItem<ModifierChip>[] {
  const filed = new Set<ModifierChip>(rows.map((row) => row.choice.category));
  return MODIFIER_CHIPS.filter((each) => each.chip === "All" || filed.has(each.chip));
}

/** One modifier the picker offers. */
export interface ModifierPickRow {
  choice: ModifierChoice;
  /** The feature's key, else the modifier's: unique among the rows. */
  key: string;
  label: string;
  /** Its effects, a line each as the game words them: "+10% Minerals"; empty for none. */
  effects: string[];
  /** The row's hover text: its localised description and what it needs, when it has them. */
  description: string | null;
  /** The planet's class makes it a terraforming candidate with this modifier. */
  usual: boolean;
  /** The planet has it already, so adding it again is refused; for several, every one has it. */
  held: boolean;
  /** How many of several planets an add reaches, those without it; `null` for one planet. */
  lacking: number | null;
  /** What the search matches, lower case: name, effects, category and keys. */
  search: string;
}

/** Whether a planet with the modifiers and features `has` has `modifier`, or the feature that applies it. */
export function holdsModifier(
  has: readonly string[],
  modifier: string,
  feature: string | null,
): boolean {
  return has.includes(modifier) || (feature !== null && has.includes(feature));
}

/**
 * The picker's rows for a body that has the modifiers and features `has`, by name. `usual` is the
 * terraforming candidate modifier the body's class links to, and `needs` says what terraforming
 * with a candidate modifier needs. With `spread`, what each of several planets has, a row counts
 * the planets without it.
 */
export function modifierPickRows(
  choices: readonly ModifierChoice[],
  has: readonly string[],
  usual: string | null,
  needs: (modifier: string) => string,
  spread?: readonly (readonly string[])[],
): ModifierPickRow[] {
  const rows = choices.map((choice): ModifierPickRow => {
    const label = choice.view.name || choice.view.key;
    const effects = choice.view.effects.map((e) => e.text);
    const need = choice.category === "Terraforming" ? needs(choice.modifier) : null;
    const described = [choice.description, need]
      .filter((text): text is string => !!text)
      .join("\n\n");
    const lacking =
      spread === undefined
        ? null
        : spread.filter((each) => !holdsModifier(each, choice.modifier, choice.feature)).length;
    return {
      choice,
      key: choice.feature ?? choice.modifier,
      label,
      effects,
      description: described === "" ? null : described,
      usual: choice.modifier === usual,
      held: lacking === null ? holdsModifier(has, choice.modifier, choice.feature) : lacking === 0,
      lacking,
      search: searchText([
        label,
        effects.join(", "),
        choice.category,
        choice.feature ?? "",
        choice.modifier,
      ]),
    };
  });
  return byLabel(rows);
}

/**
 * The rows `chip` and `query` leave, as the list shows them: under All, the usual ones first, then
 * everything else, as one list without a heading when none is usual.
 */
export function modifierSections<R extends ModifierPickRow>(
  rows: readonly R[],
  chip: ModifierChip,
  query: string,
): PickerSection<R>[] {
  return pickerSections(rows, chip, query, (row, each) => row.choice.category === each, "");
}

/** The line that confirms an add: "Added Mineral Poor", or "Added Mineral Poor for 360 days". */
export function addedModifierLine(row: ModifierPickRow, days: number | null): string {
  return days === null
    ? t("details.modifier.added", { name: row.label })
    : t("details.modifier.added_for", { name: row.label, days: msg("counts.day", { n: days }) });
}

/** The most days the game counts to. */
const MOST_DAYS = 2 ** 31 - 1;

/** What is wrong with the days typed: no whole number above zero, or more than the game counts to. */
export type DaysFault = "wrong" | "too_many";

/** A days field's text as days, or what is wrong with it. */
export function parseDays(text: string): number | DaysFault {
  const n = Number(text.trim());
  if (!Number.isInteger(n) || n <= 0) return "wrong";
  return n <= MOST_DAYS ? n : "too_many";
}

/** What to say of a fault in the days typed. */
export function daysFaultText(fault: DaysFault): string {
  return fault === "wrong"
    ? t("entity.modifier_duration.wrong_days")
    : t("entity.modifier_duration.too_many_days", { n: String(MOST_DAYS) });
}
