import type { GalaxySetting } from "../../../generated/GalaxySetting";
import type { GalaxySettings } from "../../../generated/GalaxySettings";
import type { Op } from "../../../generated/Op";
import { OLD_SCALING_WORDS, SETTING_WORDS, START_YEAR } from "../../../generated/constants";
import type { MessageKey } from "../../../lib/i18n";
import { readableKey } from "../../../lib/names";
import { crisisTypeKey, difficultyKey, scalingKey } from "../../../lib/openRows";

export const KALEIDOSCOPE_VALUE: MessageKey = "galaxy.settings.kaleidoscope_value";
export const KALEIDOSCOPE_TITLE: MessageKey = "galaxy.settings.kaleidoscope_title";
export const VICTORY_YEAR_REACHED: MessageKey = "galaxy.settings.victory_year_reached";

type SettingKey = GalaxySetting["key"];
/** The settings whose value is one of the game's words. */
export type WordKey = Extract<GalaxySetting, { value: string }>["key"];
export type NumberKey = Exclude<SettingKey, WordKey>;

/** How a setting's number is typed: a calendar year, a whole count or a multiplier. */
export type NumberForm = "year" | "count" | "number";

export interface NumberSetting {
  key: NumberKey;
  form: NumberForm;
  label: MessageKey;
}

/** A row of the block: a choice, or the numbers that share its label. */
export type SettingRow =
  | { kind: "word"; key: WordKey; label: MessageKey }
  | { kind: "numbers"; label: MessageKey; numbers: readonly NumberSetting[] };

const word = (key: WordKey, label: MessageKey): SettingRow => ({ kind: "word", key, label });

const number = (key: NumberKey, label: MessageKey, form: NumberForm = "number"): SettingRow => ({
  kind: "numbers",
  label,
  numbers: [{ key, form, label }],
});

/** The settings a player changes most, in the setup screen's order. */
export const SETUP_ROWS: readonly SettingRow[] = [
  word("difficulty", "galaxy.settings.difficulty"),
  word("scaling", "galaxy.settings.scaling"),
  word("aggressiveness", "galaxy.settings.aggressiveness"),
  word("crisis_type", "galaxy.settings.crisis"),
  number("crises", "galaxy.settings.crisis_strength"),
  number("mid_game_start", "galaxy.settings.mid_game_year", "year"),
  number("end_game_start", "galaxy.settings.end_game_year", "year"),
  number("victory_year", "galaxy.settings.victory_year", "year"),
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
  number("voidworms_scaling", "galaxy.settings.voidworm_scaling"),
  number("cutholoids_scaling", "galaxy.settings.cutholoid_scaling"),
  number("fallen_empire_strength_scale", "galaxy.settings.fallen_empire_strength"),
];

/** What the empires pay and may hold, in the setup screen's order. */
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
    if (row.kind === "word") return settings[row.key] === null ? [] : [row];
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

/** The words offered for a setting that now reads `held`: a 3.4 save's `scaling` keeps its own two. */
export function offeredWords(key: WordKey, held: string): SettingWord[] {
  const old: readonly string[] = OLD_SCALING_WORDS;
  const words = key === "scaling" && old.includes(held) ? old : SETTING_WORDS[key];
  return words.map((word) => settingWord(key, word));
}

export function settingWord(key: WordKey, word: string): SettingWord {
  const known: readonly string[] = [...SETTING_WORDS[key], ...OLD_SCALING_WORDS];
  const fallback = known.includes(word) ? readableKey(word.replace(/^scaling_/, "")) : word;
  return { word, name: WORD_NAMES[key](word), fallback };
}

/** A setting's number as its field shows it. */
export function shownNumber(form: NumberForm, value: number): number {
  return form === "year" ? START_YEAR + value : value;
}

/** The number a field's text sets, as the save writes it, or null for one it cannot write. */
export function typedSetting(form: NumberForm, typed: number): number | null {
  if (form === "number") return typed;
  const whole = Math.round(form === "year" ? typed - START_YEAR : typed);
  return whole < 0 ? null : whole;
}

export function setSetting(key: SettingKey, value: string | number): Op {
  return { type: "SetGalaxySetting", setting: { key, value } as GalaxySetting };
}

/** Whether a save dated `date` has played as many years as its `victoryYear`, which ends the game. */
export function victoryYearReached(victoryYear: number | null, date: string | undefined): boolean {
  const year = Number.parseInt(date ?? "", 10);
  return victoryYear !== null && year - START_YEAR >= victoryYear;
}
