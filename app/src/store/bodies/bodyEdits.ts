/** Adding a body to a system of the open save. */
import type { BodyAsk } from "../../api/bodies";
import * as ipc from "../../api/ipc";
import type { OrbitPlacement } from "../../generated/OrbitPlacement";
import { BODIES_NEED_GAME_DATA } from "../../lib/addBody";
import { t } from "../../lib/i18n/index";
import { newSeed } from "../../lib/random";
import { runAnswered } from "../editor/editorEdits";
import { useGameDataStore } from "../gameDataStore";
import { useSceneStore } from "../sceneStore";

/**
 * Rolls `ask`'s body into its system in one edit. The new body is selected alone with its page
 * open. Refused without game data.
 */
export async function addBody(ask: BodyAsk): Promise<boolean> {
  const gameData = useGameDataStore.getState().status === "ready";
  const added = await runAnswered(() => ipc.addBody(ask), {
    refusal: gameData ? null : t(BODIES_NEED_GAME_DATA),
  });
  if (added === null || added.planets.length === 0) return false;
  useSceneStore.getState().showBody(ask.system, added.planets[0]);
  return true;
}

/**
 * `addBody` into system `system` at `at` about what it orbits: a moon of `parent`, or a planet for
 * null, of `planetClass` or a class drawn at its orbit for null.
 */
export function addBodyAt(
  system: number,
  at: OrbitPlacement,
  parent: number | null = null,
  planetClass: string | null = null,
): Promise<boolean> {
  return addBody({
    system,
    parent,
    class: planetClass,
    size: null,
    radius: at.radius,
    angle: at.angle,
    seed: newSeed(),
    look: null,
  });
}
