import { useEffect, useMemo } from "react";
import { bothRead, valueOf } from "../lib/read";
import { hasGameData, useGameDataStore, useLoadedNow } from "../store/gameDataStore";
import { starClassPicks, useGeneratorStore } from "../store/gameData/generatorStore";
import { requestRegistry, useRegistry } from "../store/gameData/registryReads";
import { useStarClassLabel } from "./useStarClassLabel";

/** Asks for whichever of the star classes and the picks couldn't be read. */
function retryGenerator(): void {
  requestRegistry("rolledStarClasses");
  if (useGeneratorStore.getState().picks.kind === "failed") {
    useGeneratorStore.getState().refreshPicks();
  }
}

/**
 * The generator's star classes, each multiple star named by its bodies, and the add-system picks,
 * asked for once game data is loaded. `fresh` reads the picks again on every mount, since each add
 * changes what the galaxy holds. `read` says whether both are here, and `retry` asks again.
 */
export function useGeneratorData(fresh = false) {
  const gameData = useGameDataStore(hasGameData);
  const loaded = useLoadedNow();
  const starClasses = useRegistry("rolledStarClasses");
  const picksRead = useGeneratorStore((s) => s.picks);
  const askPicks = fresh || picksRead.kind === "waiting";
  useEffect(() => {
    if (gameData && askPicks) useGeneratorStore.getState().refreshPicks();
  }, [gameData, askPicks, loaded]);
  const picks = valueOf(picksRead);
  const plain = useMemo(() => starClassPicks(picks, valueOf(starClasses)), [picks, starClasses]);
  const label = useStarClassLabel(plain.map((c) => c.key));
  const stars = plain.map((c) => ({ ...c, label: label(c.key, c.label) }));
  const read = useMemo(() => bothRead(starClasses, picksRead), [starClasses, picksRead]);
  return { gameData, picks, stars, read, retry: retryGenerator };
}

function retryStars(): void {
  requestRegistry("arrangements");
  requestRegistry("starTypes");
}

/**
 * The arrangements a binary or trinary is built in and the star types a slot offers, asked for
 * once game data is loaded and the document builds systems from chosen stars. `read` says whether
 * both are here, and `retry` asks again for one that couldn't be read.
 */
export function useStarData() {
  const arrangements = useRegistry("arrangements");
  const starTypes = useRegistry("starTypes");
  const read = useMemo(() => bothRead(arrangements, starTypes), [arrangements, starTypes]);
  return {
    arrangements: valueOf(arrangements),
    starTypes: valueOf(starTypes),
    read,
    retry: retryStars,
  };
}
