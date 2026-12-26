import { bodyClassName } from "../../../../../lib/details/labels";
import type { PlanetEditAdapter } from "../../../../../lib/details/picker";
import {
  DEFAULT_MODEL,
  modelLabel,
  modelRows,
  MODEL_TITLE,
  MODELS_NEED_GAME_DATA,
} from "../../../../../lib/details/planetModel";
import { valueOf } from "../../../../../lib/read";
import { useGameDataStore } from "../../../../../store/gameDataStore";
import { useT } from "../../../../../store/app/languageStore";
import {
  requestRegistry,
  useRegistry,
  useShownRegistry,
} from "../../../../../store/gameData/registryReads";
import { EditRow, PickerField } from "../../../../EditField";
import { ReadNote } from "../../../../ReadLine";
import { useUnread } from "./useUnread";

/**
 * A planet's model, `current` being the one it has, picked from the install's models and sent to
 * `edits`.
 */
export function PlanetModelField({
  edits,
  planetClass,
  current,
}: {
  edits: PlanetEditAdapter;
  planetClass: string;
  current: string | null;
}) {
  const t = useT();
  const read = useRegistry("planetModels");
  const label = modelLabel(valueOf(useShownRegistry("planetModels", false)), current);
  const names = useGameDataStore((s) => s.names);
  const className = bodyClassName(planetClass, names);
  const rows = modelRows(valueOf(read) ?? [], planetClass, className, current);
  const clearable = current !== null;
  const unread = useUnread(read, MODELS_NEED_GAME_DATA, "details.model.reading", clearable);
  return (
    <>
      <EditRow label={t("entity.model.label")}>
        <PickerField
          label={t("entity.model.label")}
          title={t(MODEL_TITLE)}
          disabledReason={unread}
          current={{ key: current ?? DEFAULT_MODEL, label }}
          items={rows}
          onPick={(key) => void edits.setModel(key, current)}
        />
      </EditRow>
      <ReadNote read={read} onRetry={() => requestRegistry("planetModels")} />
    </>
  );
}
