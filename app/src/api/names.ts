/**
 * The loaded localisation: names and texts by key.
 * Command and argument names match `app/src-tauri/src/commands/names.rs`.
 */
import { invoke } from "./invoke";
import type { NameTemplate } from "../generated/NameTemplate";

/** Localised names for `keys`; only the keys that resolved are present. */
export function getNames(keys: string[]): Promise<Record<string, string>> {
  return invoke<Record<string, string>>("get_names", { keys });
}

/** Texts for `keys` with the game's `£icon£` and `§X…§!` markup kept; only the keys that resolved are present. */
export function getGameTexts(keys: string[]): Promise<Record<string, string>> {
  return invoke<Record<string, string>>("get_game_texts", { keys });
}

/** Each templated name as the game shows it; without game data, the save's stand-in. */
export function resolveNames(names: NameTemplate[]): Promise<string[]> {
  return invoke<string[]>("resolve_names", { names });
}

/** Each key's localisation entry as written, its `$KEY$` references kept; only the keys it has. */
export function getRawNames(keys: string[]): Promise<Record<string, string>> {
  return invoke<Record<string, string>>("get_raw_names", { keys });
}
