import type { AmbientObjectView } from "../generated/AmbientObjectView";
import { t } from "../lib/i18n";
import { AMBIENT_OBJECTS_NEED_GAME_DATA } from "../lib/megastructures/ambientObjectAdd";
import type { Read } from "../lib/read";
import { hasGameData, useGameDataStore } from "../store/gameDataStore";
import { useShownRegistry } from "../store/registryReads";

/**
 * The ambient objects of the loaded game data. `problem` says that there is none to read them
 * from.
 */
export function useAmbientObjectViews(): {
  read: Read<ReadonlyMap<string, AmbientObjectView>>;
  problem: string | null;
} {
  const ready = useGameDataStore(hasGameData);
  const read = useShownRegistry("ambientObjects");
  return { read, problem: ready ? null : t(AMBIENT_OBJECTS_NEED_GAME_DATA) };
}
