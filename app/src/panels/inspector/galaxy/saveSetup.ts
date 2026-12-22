import type { GalaxySetting } from "../../../generated/GalaxySetting";
import type { GalaxySettings } from "../../../generated/GalaxySettings";
import type { Op } from "../../../generated/Op";
import type { SettingRange } from "../../../generated/SettingRange";
import {
  OLD_SCALING_OFF,
  SETTING_WORDS,
  SETTING_WORDS_SINCE,
  START_YEAR,
} from "../../../generated/constants";
import { t, type MessageKey } from "../../../lib/i18n";
import { readableKey } from "../../../lib/names";
import { crisisTypeKey, difficultyKey, scalingKey } from "../../../lib/openRows";
import { compareVersions, versionNumber } from "../../../lib/version";

export const KALEIDOSCOPE_VALUE: MessageKey = "galaxy.settings.kaleidoscope_value";
export const KALEIDOSCOPE_TITLE: MessageKey = "galaxy.settings.kaleidoscope_title";
export const VICTORY_YEAR_REACHED: MessageKey = "galaxy.settings.victory_year_reached";
export const TIMED_VICTORY_OFF: MessageKey = "galaxy.settings.victory_off";

type SettingKey = GalaxySetting["key"];
/** The settings whose value is one of the game's words. */
export type WordKey = Extract<GalaxySetting, { value: string }>["key"];
export type NumberKey = Extract<GalaxySetting, { value: number }>["key"];
export type ToggleKey = Extract<GalaxySetting, { value: boolean }>["key"];

/** How a setting's number is typed: a calendar year, a whole count or a multiplier. */
export type NumberForm = "year" | "count" | "number";

export interface NumberSetting {
  key: NumberKey;
  form: NumberForm;
  label: MessageKey;
}

/** A row of the block: a choice, a yes or no, or the numbers that share its label. */
export type SettingRow =
  | { kind: "word"; key: WordKey; label: MessageKey }
  | { kind: "toggle"; key: ToggleKey; name: string; fullName: MessageKey; label: MessageKey }
  | { kind: "numbers"; label: MessageKey; numbers: readonly NumberSetting[] };

const word = (key: WordKey, label: MessageKey): SettingRow => ({ kind: "word", key, label });

const number = (key: NumberKey, label: MessageKey, form: NumberForm = "number"): SettingRow => ({
  kind: "numbers",
  label,
  numbers: [{ key, form, label }],
});

/** The settings a player changes most. */
export const SETUP_ROWS: readonly SettingRow[] = [
  word("difficulty", "galaxy.settings.difficulty"),
  {
    kind: "toggle",
    key: "difficulty_adjusted_ai_modifiers",
    name: "DIFFICULTY_ADJUSTED_AI_MODIFIERS",
    fullName: "galaxy.settings.difficulty_adjusted_ai_modifiers",
    label: "galaxy.settings.ai_modifiers",
  },
  word("scaling", "galaxy.settings.scaling"),
  word("aggressiveness", "galaxy.settings.aggressiveness"),
  word("crisis_type", "galaxy.settings.crisis"),
  number("crises", "galaxy.settings.crisis_strength"),
  number("mid_game_start", "galaxy.settings.mid_game_year", "year"),
  number("end_game_start", "galaxy.settings.end_game_year", "year"),
  number("victory_year", "galaxy.settings.victory_year", "year"),
  number("voidworms_scaling", "galaxy.settings.voidworm_scaling"),
  number("cutholoids_scaling", "galaxy.settings.cutholoid_scaling"),
  number("fallen_empire_strength_scale", "galaxy.settings.fallen_empire_strength"),
];

/** How often cosmic storms come and what they do. */
export const STORM_ROWS: readonly SettingRow[] = [
  {
    kind: "numbers",
    label: "galaxy.settings.storm_chance",
    numbers: [
      {
        key: "cosmic_storm_early_game_spawn_chance_scale",
        form: "number",
        label: "galaxy.settings.storm_chance_early",
      },
      {
        key: "cosmic_storm_mid_game_spawn_chance_scale",
        form: "number",
        label: "galaxy.settings.storm_chance_mid",
      },
      {
        key: "cosmic_storm_late_game_spawn_chance_scale",
        form: "number",
        label: "galaxy.settings.storm_chance_late",
      },
    ],
  },
  {
    kind: "numbers",
    label: "galaxy.settings.storm_cap",
    numbers: [
      {
        key: "cosmic_storm_early_game_spawn_max_cap",
        form: "count",
        label: "galaxy.settings.storm_cap_early",
      },
      {
        key: "cosmic_storm_mid_game_spawn_max_cap",
        form: "count",
        label: "galaxy.settings.storm_cap_mid",
      },
      {
        key: "cosmic_storm_late_game_spawn_max_cap",
        form: "count",
        label: "galaxy.settings.storm_cap_late",
      },
    ],
  },
  number("cosmic_storm_spawn_cooldown_scale", "galaxy.settings.storm_cooldown"),
  number("cosmic_storm_devastation", "galaxy.settings.storm_devastation"),
];

/** What the empires pay and may hold. */
export const COST_ROWS: readonly SettingRow[] = [
  number("technology", "galaxy.settings.technology"),
  word("technology_difficulty_scale", "galaxy.settings.technology_difficulty_scale"),
  number("traditions", "galaxy.settings.traditions"),
  number("naval_capacity_mult", "galaxy.settings.naval_capacity"),
  number("command_limit_galaxy_mult", "galaxy.settings.command_limit"),
  number("logistic_ceiling", "galaxy.settings.logistic_ceiling"),
  number("logistic_ceiling_v2", "galaxy.settings.logistic_ceiling"),
  number("growth_scale", "galaxy.settings.growth_scale"),
  number("logistics_fleet_upkeep_costs", "galaxy.settings.fleet_upkeep"),
  number("logistics_planet_deficit_costs", "galaxy.settings.planet_deficit"),
  number("ideology_reach_scaling", "galaxy.settings.ideology_reach"),
];

/** The rows, and the numbers of each, whose key the save writes. */
export function heldRows(rows: readonly SettingRow[], settings: GalaxySettings): SettingRow[] {
  return rows.flatMap((row): SettingRow[] => {
    if (row.kind !== "numbers") return settings[row.key] === null ? [] : [row];
    const numbers = row.numbers.filter(({ key }) => settings[key] !== null);
    return numbers.length === 0 ? [] : [{ ...row, numbers }];
  });
}

/** The localisation key the game's setup screen names a setting's word by. */
const WORD_NAMES: Record<WordKey, (word: string) => string> = {
  difficulty: difficultyKey,
  scaling: scalingKey,
  aggressiveness: (word) => `AGGRESSIVENESS_${word.toUpperCase()}`,
  crisis_type: crisisTypeKey,
  technology_difficulty_scale: (word) => `DIFF_TECH_${word.toUpperCase()}`,
};

export interface SettingWord {
  word: string;
  /** The game's localisation key for it. */
  name: string;
  /** What it is called with no name from the game: readable, or as the save writes one the editor doesn't know. */
  fallback: string;
}

/** `scaling` as a save wrote it before its value was a word of its own: only off has been seen. */
const isOldScaling = (key: WordKey, held: string) =>
  key === "scaling" && (held === OLD_SCALING_OFF || held === "yes");

/** The words the game of a save's `version` has for a setting that now reads `held`. */
export function offeredWords(
  key: WordKey,
  held: string,
  version: string | undefined,
): SettingWord[] {
  if (isOldScaling(key, held)) return [settingWord(key, OLD_SCALING_OFF)];
  const from = versionNumber(version ?? "");
  const words: readonly string[] = SETTING_WORDS[key];
  return words
    .filter((word) => {
      const since = SETTING_WORDS_SINCE[word];
      return since === undefined || from === null || compareVersions(from, since) >= 0;
    })
    .map((word) => settingWord(key, word));
}

export function settingWord(key: WordKey, word: string): SettingWord {
  const words: readonly string[] = SETTING_WORDS[key];
  const known = words.includes(word) || isOldScaling(key, word);
  const fallback = known ? readableKey(word.replace(/^scaling_/, "")) : word;
  return { word, name: WORD_NAMES[key](word), fallback };
}

/** A setting's number as its field shows it. */
export function shownNumber(form: NumberForm, value: number): number {
  return form === "year" ? START_YEAR + value : value;
}

/** The largest year or count the op carries: 32 bits. */
const LARGEST = 2 ** 32 - 1;

/** What a field's typed number sets, as the save writes it, or why the save cannot hold it. */
export function typedSetting(
  form: NumberForm,
  typed: number,
): { value: number } | { refusal: string } {
  if (form === "number") return { value: typed };
  const value = Math.round(form === "year" ? typed - START_YEAR : typed);
  if (value > LARGEST) return { refusal: t("galaxy.settings.too_large") };
  if (value >= 0) return { value };
  return {
    refusal:
      form === "year"
        ? t("galaxy.settings.year_too_early", { min: String(START_YEAR) })
        : t("galaxy.settings.count_below_zero"),
  };
}

export function setSetting(key: SettingKey, value: string | number | boolean): Op {
  return { type: "SetGalaxySetting", setting: { key, value } as GalaxySetting };
}

/** Whether `victoryYear` is the setup screen's highest, which the game reads as no timed victory. */
export function timedVictoryOff(
  victoryYear: number | null,
  range: SettingRange | undefined,
): boolean {
  return range !== undefined && victoryYear === range.max;
}

/** Whether a save dated `date` has played as many years as its `victoryYear`, when the game can end. */
export function victoryYearReached(victoryYear: number | null, date: string | undefined): boolean {
  const year = Number.parseInt(date ?? "", 10);
  return victoryYear !== null && year - START_YEAR >= victoryYear;
}
