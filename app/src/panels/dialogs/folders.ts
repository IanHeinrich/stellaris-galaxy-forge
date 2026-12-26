/** The two folders the player can point the app at, for Setup and the Game data menu alike. */
import { open } from "@tauri-apps/plugin-dialog";
import { t, type MessageKey } from "../../lib/i18n";
import { LOCATE_USER_DIR } from "../../lib/userDir";
import { reportFailure } from "../../store/fileSessionStore";
import { useGameDataStore } from "../../store/gameDataStore";

/** Has the system ask for a folder and hands the one picked to `take`; a failure shows on the session. */
function pickFolder(title: MessageKey, take: (path: string) => Promise<void> | void): void {
  const pick = async () => {
    const picked = await open({ directory: true, multiple: false, title: t(title) });
    if (typeof picked === "string") await take(picked);
  };
  reportFailure(pick());
}

/** Picks the Stellaris install and reads it, so a folder that isn't one is told of at once. */
export function locateInstall(): void {
  pickFolder("file.setup.locate_title", (path) => useGameDataStore.getState().load(path));
}

/** Picks the folder with the mods and saves; one that holds none is refused, with the reason beside it. */
export function locateUserDir(): void {
  pickFolder(LOCATE_USER_DIR, (path) => useGameDataStore.getState().chooseUserDir(path));
}
