import { bodyClassName } from "../../../lib/details/labels";
import type { PlanetLook } from "../../../lib/details/picker";
import { landscapeRow } from "../../../lib/details/planetLandscape";
import { modelLabel, MODEL_TITLE } from "../../../lib/details/planetModel";
import type { MessageKey } from "../../../lib/i18n";
import { valueOf } from "../../../lib/read";
import { listed } from "../../../lib/text";
import { useT } from "../../../store/app/languageStore";
import { useShownRegistry } from "../../../store/gameData/registryReads";
import { useGameDataStore } from "../../../store/gameDataStore";
import { usePlanetLookStore } from "../../../store/pickers/planetLookStore";
import { EditRow } from "../../EditField";
import "./builders.css";

/**
 * The Look row of the page of planet or star `body` of `system`: what it has in place of its class's own
 * look, and the button that opens the window to change it.
 */
export function LookField({
  system,
  body,
  planetClass,
  current,
  title = MODEL_TITLE,
}: {
  system: number;
  body: number;
  planetClass: string;
  current: PlanetLook;
  /** The button's hover text. */
  title?: MessageKey;
}) {
  const t = useT();
  const open = usePlanetLookStore((s) => s.open);
  const models = valueOf(useShownRegistry("planetModels", current.model !== null));
  const landscapes = valueOf(useShownRegistry("planetLandscapes", current.landscape !== null));
  const names = useGameDataStore((s) => s.names);

  const set: string[] = [];
  if (current.model !== null) {
    set.push(t("entity.look.set_model", { name: modelLabel(models, current.model) }));
  }
  if (current.landscape !== null) {
    const className = bodyClassName(planetClass, names);
    const { label } = landscapeRow(landscapes, planetClass, className, current.landscape);
    set.push(t("entity.look.set_landscape", { name: label }));
  }
  if (current.ring) set.push(t("entity.common.ring"));
  return (
    <>
      <EditRow label={t("entity.look.label")}>
        {set.length === 0 && <span className="look-set">{t("entity.look.class_own")}</span>}
        <button
          type="button"
          className="edit-field look-edit"
          aria-haspopup="dialog"
          title={t(title)}
          onClick={() => open(system, body)}
        >
          <span className="edit-field-icon" aria-hidden="true">
            ✎
          </span>
          {t("entity.look.edit")}
        </button>
      </EditRow>
      {set.length > 0 && <span className="look-set">{listed(set, "comma")}</span>}
    </>
  );
}
