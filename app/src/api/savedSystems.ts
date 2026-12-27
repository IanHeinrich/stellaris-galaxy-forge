/**
 * My systems: the systems the player saved to a list of the app's own.
 * Command and argument names match `app/src-tauri/src/commands/saved_systems.rs`.
 */
import { invoke } from "./invoke";
import type { EditResult } from "../generated/EditResult";
import type { ImportedSystem } from "../generated/ImportedSystem";
import type { PlacedSystem } from "../generated/PlacedSystem";
import type { SavedSystemList } from "../generated/SavedSystemList";
import type { SavedSystemPick } from "../generated/SavedSystemPick";
import type { SavedSystemPreview } from "../generated/SavedSystemPreview";

/** Calls `get_saved_systems`: every system the player saved, and why each other file there can't be read. */
export function getSavedSystems(): Promise<SavedSystemList> {
  return invoke<SavedSystemList>("get_saved_systems");
}

/**
 * Calls `preview_saved_system`: what `saveSystem` would keep of `system`, and what it would leave.
 * The command's doc says what it refuses.
 */
export function previewSavedSystem(system: number): Promise<SavedSystemPreview> {
  return invoke<SavedSystemPreview>("preview_saved_system", { system });
}

/**
 * Calls `save_system`: save `system` to the list under `name`, or its own for null, in place of the
 * saved system `replace`. A name another one has gets the next number.
 */
export function saveSystem(
  system: number,
  name: string | null,
  replace: string | null,
): Promise<SavedSystemPick> {
  return invoke<SavedSystemPick>("save_system", { system, name, replace });
}

/** Calls `rename_saved_system`: name the saved system `id` `name`. A name another one has is refused. */
export function renameSavedSystem(id: string, name: string): Promise<void> {
  return invoke<void>("rename_saved_system", { id, name });
}

/** Calls `delete_saved_system`: delete the saved system `id` and its file. */
export function deleteSavedSystem(id: string): Promise<void> {
  return invoke<void>("delete_saved_system", { id });
}

/** Calls `export_saved_system`: write the saved system `id` to the file at `path`. */
export function exportSavedSystem(id: string, path: string): Promise<void> {
  return invoke<void>("export_saved_system", { id, path });
}

/** Calls `import_saved_systems`: add the system in each file of `paths`, answering for each in order. */
export function importSavedSystems(paths: string[]): Promise<ImportedSystem[]> {
  return invoke<ImportedSystem[]>("import_saved_systems", { paths });
}

/** Calls `show_saved_system`: the system `addSavedSystem` adds at (x, y). Nothing is written. */
export function showSavedSystem(id: string, x: number, y: number): Promise<PlacedSystem[]> {
  return invoke<PlacedSystem[]>("show_saved_system", { id, x, y });
}

/**
 * Calls `add_saved_system`: add the saved system `id` at (x, y), joined by a lane to each system of
 * `links`. The command's doc says what it refuses.
 */
export function addSavedSystem(
  id: string,
  x: number,
  y: number,
  links: number[],
): Promise<EditResult> {
  return invoke<EditResult>("add_saved_system", { id, x, y, links });
}
