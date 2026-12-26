/** Adding a body to a system of the open save. */
import * as ipc from "../../api/ipc";
import type { OrbitPlacement } from "../../generated/OrbitPlacement";
import { BODIES_NEED_GAME_DATA } from "../../lib/addBody";
import { t } from "../../lib/i18n/index";
import { newSeed } from "../../lib/random";
import { runAnswered } from "../editor/editorEdits";
import { useGameDataStore } from "../gameDataStore";
import { useSceneStore } from "../sceneStore";

/**
 * Rolls a body into system `system` of the open save in one edit, at `at` about what it orbits:
 * a moon of `parent`, or a planet for null, of `planetClass` or a class drawn at its orbit for
 * null. The new body is selected alone with its page open. Refused without game data.
 */
export async function addBodyAt(
  system: number,
  at: OrbitPlacement,
  parent: number | null = null,
  planetClass: string | null = null,
): Promise<boolean> {
  const gameData = useGameDataStore.getState().status === "ready";
  const added = await runAnswered(
    () => ipc.addBody(system, parent, planetClass, null, at.radius, at.angle, newSeed()),
    { refusal: gameData ? null : t(BODIES_NEED_GAME_DATA) },
  );
  if (added === null || added.planets.length === 0) return false;
  useSceneStore.getState().showBody(system, added.planets[0]);
  return true;
}
