import type { MessageKey } from "../../../lib/i18n";
import { valueOf } from "../../../lib/read";
import { useT } from "../../../store/app/languageStore";
import { useShownRegistry } from "../../../store/gameData/registryReads";
import { useGameDataStore } from "../../../store/gameDataStore";
import { leftOut, type LeftOut } from "./look";

const NOTES: Readonly<Record<LeftOut, MessageKey>> = {
  rays: "entity.look.rays_in_game",
  crystals: "entity.look.crystals_in_game",
  parts: "entity.look.parts_in_game",
};

/**
 * Says what the picture of a star of class `planetClass` with `model`, or its class's own where that
 * is null, leaves out; nothing for one shown whole.
 */
export function LeftOutNote({ planetClass, model }: { planetClass: string; model: string | null }) {
  const t = useT();
  const find = valueOf(useShownRegistry("planetModels", false));
  const planetClasses = useGameDataStore((s) => s.planetClasses);
  const starClasses = useGameDataStore((s) => s.starClasses);
  const out = leftOut(planetClass, model, find, { planetClasses, starClasses });
  return out && <span className="muted">{t(NOTES[out])}</span>;
}
