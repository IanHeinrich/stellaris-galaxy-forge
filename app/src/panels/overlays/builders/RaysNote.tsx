import { valueOf } from "../../../lib/read";
import { showsStarModel } from "../../../map/system/look";
import { useT } from "../../../store/app/languageStore";
import { useShownRegistry } from "../../../store/gameData/registryReads";
import { useGameDataStore } from "../../../store/gameDataStore";

/**
 * Says that the rays of a star of class `planetClass` with `model`, or its class's own where that is
 * null, are missing from its picture; nothing for a model with none or one shown whole.
 */
export function RaysNote({ planetClass, model }: { planetClass: string; model: string | null }) {
  const t = useT();
  const find = valueOf(useShownRegistry("planetModels", false));
  const planetClasses = useGameDataStore((s) => s.planetClasses);
  const starClasses = useGameDataStore((s) => s.starClasses);
  const shown = model ?? planetClasses.get(planetClass)?.star_model;
  if (shown === undefined || showsStarModel(shown, { planetClasses, starClasses })) return null;
  if (model !== null && find?.((m) => m.entity === model)?.star !== true) return null;
  return <span className="muted">{t("entity.look.rays_in_game")}</span>;
}
