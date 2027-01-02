/** What the user's folders and the launcher say of the Paint a Galaxy mod, and what the export dialog shows of it. */
import { documentCapabilities } from "../../lib/capabilities";
import { getPaintLayer, useFileSessionStore } from "../fileSessionStore";
import { useGameDataStore } from "../gameDataStore";
import { noteReservedSpawns } from "../issueNotes";
import { useLayoutStore } from "../app/layoutStore";
import { rereadOpenScreen } from "../file/openScreenStore";
import { usePaintModStore } from "../file/paintModStore";

// Game data landing, at start or on a reload, means the launcher's playset was read again, and
// what it says of the playset decides whether the open scenario's reserved seats are noted.
// The launcher is polled only while something on screen would change with its answer.
export function followPaintMod(): void {
  useGameDataStore.subscribe((state, previous) => {
    if (state.summary !== previous.summary && state.summary !== null) {
      void usePaintModStore.getState().refresh();
    }
  });
  usePaintModStore.subscribe((state, previous) => {
    if (state.paintMod !== previous.paintMod || state.known !== previous.known) {
      noteReservedSpawns();
    }
  });

  let stopWatch: (() => void) | null = null;
  const syncWatch = () => {
    const wanted = paintModPollWanted();
    if (wanted && stopWatch === null) {
      stopWatch = usePaintModStore.getState().watch();
    } else if (!wanted && stopWatch !== null) {
      stopWatch();
      stopWatch = null;
    }
  };
  usePaintModStore.subscribe(syncWatch);
  useFileSessionStore.subscribe(syncWatch);
  useLayoutStore.subscribe(syncWatch);
}

/**
 * Whether a fresh answer about the mod could change what is on screen: the mod is not enabled,
 * and either a Paint a Galaxy choice is ticked in an open dialog, or a scenario is open that is
 * on the mod's layer (the badge warns until the mod is enabled) or off it with the notice still up.
 */
function paintModPollWanted(): boolean {
  const { paintMod, noticeDismissed } = usePaintModStore.getState();
  if (paintMod?.enabled === true) return false;
  const file = useFileSessionStore.getState();
  if (useLayoutStore.getState().scenarioDialog || file.pendingExport !== null) {
    return usePaintModStore.getState().paintChoice;
  }
  if (file.status !== "ready" || !documentCapabilities(file).create_systems) return false;
  return getPaintLayer() || !noticeDismissed;
}

// The Open screen and the Paint a Galaxy mod are read from the user folder, so they are read again
// when a folder or install is chosen or forgotten, and when game data loaded again reads another.
export function followUserDir(): void {
  let readFrom: string | undefined;
  useGameDataStore.subscribe((state, previous) => {
    const chosen = state.userDir !== previous.userDir || state.installPath !== previous.installPath;
    const loaded = state.summary?.user_dir?.path;
    const moved = loaded !== undefined && loaded !== readFrom;
    if (loaded !== undefined) readFrom = loaded;
    if (chosen) void usePaintModStore.getState().refresh();
    if (chosen || moved) void rereadOpenScreen();
  });
}

// The export dialog shows what the profile ticked in it writes, so a change of profile while it is
// open previews the export again.
export function followExportProfile(): void {
  usePaintModStore.subscribe((state, previous) => {
    const file = useFileSessionStore.getState();
    if (state.paintChoice !== previous.paintChoice && file.pendingExport !== null) {
      void file.refreshExport();
    }
  });
}
