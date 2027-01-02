/**
 * Loading the game's own data from the user's install, what is known of it before it loads, and its
 * textures. Command and argument names match `app/src-tauri/src/commands/gamedata.rs`.
 */
import { invoke } from "./invoke";
import type { GameDataSummary } from "../generated/GameDataSummary";
import type { PaintModView } from "../generated/PaintModView";
import type { TextureView } from "../generated/TextureView";
import { folderArgs, type ChosenFolders } from "./folders";

/**
 * Load the game's definitions, localisation and mods from `installPath` (or the discovered install),
 * with the playset of the user folder `userDir` (or the one the command finds); emits
 * `sgf://progress` (`discover`, `definitions`, `localisation`, `done`). Rejects with `SgfError`
 * kind `no_install` when no install is found.
 */
export function loadGameData(
  installPath?: string,
  userDir?: string,
  language?: string,
): Promise<GameDataSummary> {
  return invoke<GameDataSummary>("load_game_data", {
    installPath: installPath ?? null,
    userDir: userDir ?? null,
    language: language ?? null,
  });
}

/** The language Stellaris is set to, as a localisation folder name, or null; see `stellaris_language`. */
export function stellarisLanguage(installPath?: string, userDir?: string): Promise<string | null> {
  return invoke<string | null>("stellaris_language", {
    installPath: installPath ?? null,
    userDir: userDir ?? null,
  });
}

/** The loaded game data, or null when none is loaded. */
export function gameDataSummary(): Promise<GameDataSummary | null> {
  return invoke<GameDataSummary | null>("game_data_summary");
}

export function unloadGameData(): Promise<void> {
  return invoke<void>("unload_game_data");
}

/** Start the auto-reload watcher again after the breaker paused it; a no-op without game data. */
export function resumeAutoReload(): Promise<void> {
  return invoke<void>("resume_auto_reload");
}

/**
 * The Paint a Galaxy mod in the chosen user folder, or in the one the command finds: where its
 * scenarios go and whether the playset loads it; null when it is not installed.
 */
export function paintMod(folders: ChosenFolders = {}): Promise<PaintModView | null> {
  return invoke<PaintModView | null>("paint_mod", folderArgs(folders));
}

/**
 * The font file the game writes empire names on the map in, as base64; null without game data
 * or when the install names no TrueType file for it.
 */
export function getMapFont(): Promise<string | null> {
  return invoke<string | null>("get_map_font");
}

/** One texture per key, in order, as PNG; a key that cannot be rendered carries its `error` inline. */
export function getTextures(keys: string[]): Promise<TextureView[]> {
  return invoke<TextureView[]>("get_textures", { keys });
}
