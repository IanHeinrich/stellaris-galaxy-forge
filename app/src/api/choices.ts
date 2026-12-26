/**
 * What the pickers offer from the loaded game data.
 * Command and argument names match `app/src-tauri/src/commands/choices.rs`.
 */
import { invoke } from "./invoke";
import type { AnomalyChoice } from "../generated/AnomalyChoice";
import type { DepositChoice } from "../generated/DepositChoice";
import type { DigSiteChoice } from "../generated/DigSiteChoice";
import type { FlagGroup } from "../generated/FlagGroup";
import type { FlagGroupCount } from "../generated/FlagGroupCount";
import type { FlagLevel } from "../generated/FlagLevel";
import type { FlagRow } from "../generated/FlagRow";
import type { FlagView } from "../generated/FlagView";
import type { ModifierChoice } from "../generated/ModifierChoice";
import type { PlanetLandscapeChoice } from "../generated/PlanetLandscapeChoice";
import type { PlanetModelChoice } from "../generated/PlanetModelChoice";

/**
 * Every deposit type but the null one, with its family, its category and whether the game's roll
 * could place it on a body of `planetClass` and `size`, a moon when `moon`, that holds the deposit
 * types `deposits`; empty without game data. None is usual without a class; without a size a type
 * is usual when it fits at any size the class draws.
 */
export function getDepositChoices(
  planetClass: string | null,
  size: number | null,
  moon: boolean,
  deposits: string[],
): Promise<DepositChoice[]> {
  return invoke<DepositChoice[]>("get_deposit_choices", {
    class: planetClass,
    size,
    moon,
    deposits,
  });
}

/** Every modifier a planet's page offers to add, planet features first; empty without game data. */
export function getModifierChoices(): Promise<ModifierChoice[]> {
  return invoke<ModifierChoice[]>("get_modifier_choices");
}

/**
 * Every modifier a scenario system's page offers to add, with each of `present`, the modifiers its
 * file already holds; empty without game data.
 */
export function getSystemModifierChoices(present: readonly string[]): Promise<ModifierChoice[]> {
  return invoke<ModifierChoice[]>("get_system_modifier_choices", { present });
}

/**
 * Every anomaly category a planet's page offers to add, each usual when it could turn up on a
 * body of `planetClass` and `size`, a moon when `moon`; empty without game data.
 */
export function getAnomalyChoices(
  planetClass: string | null,
  size: number | null,
  moon: boolean,
): Promise<AnomalyChoice[]> {
  return invoke<AnomalyChoice[]>("get_anomaly_choices", { class: planetClass, size, moon });
}

/** Every archaeological dig site type a planet's page offers to add; empty without game data. */
export function getDigSiteChoices(): Promise<DigSiteChoice[]> {
  return invoke<DigSiteChoice[]>("get_dig_site_choices");
}

/** Every model a planet's page offers, with the classes each is used on; empty without game data. */
export function getPlanetModels(): Promise<PlanetModelChoice[]> {
  return invoke<PlanetModelChoice[]>("get_planet_models");
}

/** Every landscape a body's page offers, with the classes that show each on their own; empty without game data. */
export function getPlanetLandscapes(): Promise<PlanetLandscapeChoice[]> {
  return invoke<PlanetLandscapeChoice[]>("get_planet_landscapes");
}

/** Calls `get_flag_groups`: the flag picker's groups for `level` that hold a flag; empty without game data. */
export function getFlagGroups(level: FlagLevel): Promise<FlagGroupCount[]> {
  return invoke<FlagGroupCount[]>("get_flag_groups", { level });
}

/** Calls `get_flags_in`: the flags of `level` in `group`, in name order; empty without game data. */
export function getFlagsIn(level: FlagLevel, group: FlagGroup): Promise<FlagRow[]> {
  return invoke<FlagRow[]>("get_flags_in", { level, group });
}

/** Calls `search_flags`: the flags of `level` whose name or label holds `text`; empty without game data. */
export function searchFlags(level: FlagLevel, text: string): Promise<FlagRow[]> {
  return invoke<FlagRow[]>("search_flags", { level, text });
}

/** Calls `get_flag`: flag `name` of `level` with every script that uses it; null without game data or for a name none uses. */
export function getFlag(level: FlagLevel, name: string): Promise<FlagView | null> {
  return invoke<FlagView | null>("get_flag", { level, name });
}
