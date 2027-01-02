import type { MessageKey } from "../lib/i18n";
import { canEdit } from "../store/fileSessionStore";
import { hasGameData, useGameDataStore } from "../store/gameDataStore";
import { useInitializerBrowserStore } from "../store/pickers/initializerBrowserStore";

/** What an entry point says while the initializers cannot be read. */
export const INITIALIZERS_NEED_GAME_DATA: MessageKey = "fields.initializers.needs_game_data";

/** Whether the browser is worth offering: a document that sets initializers, with game data to read them from. */
export function canBrowseInitializers(): boolean {
  return canEdit("create_systems") && hasGameData(useGameDataStore.getState());
}

/** Opens the browser over `targets`, unless nothing is selected or the document has no use for it. */
export function browseInitializers(targets: readonly number[]): void {
  if (!canBrowseInitializers()) return;
  useInitializerBrowserStore.getState().openFor([...targets]);
}

/** Opens the browser to spawn a new system at a world point, on `group` or on the one last picked in it. */
export function createSystemFrom(x: number, y: number, group?: string): void {
  if (!canBrowseInitializers()) return;
  useInitializerBrowserStore.getState().openToCreate(x, y, group);
}
