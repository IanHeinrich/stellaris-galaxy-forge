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
import { useT } from "../../../../../store/languageStore";
import { requestRegistry, useRegistry } from "../../../../../store/registryReads";
import { EditRow, PickerField } from "../../../../EditField";
import { ReadLine } from "../../../../ReadLine";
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
  const names = useGameDataStore((s) => s.names);
  const list = valueOf(read) ?? [];
  const rows = modelRows(list, planetClass, bodyClassName(planetClass, names), current);
  const unread = useUnread(read, MODELS_NEED_GAME_DATA, "details.model.reading");
  return (
    <EditRow label={t("entity.model.label")}>
      <PickerField
        label={t("entity.model.label")}
        title={t(MODEL_TITLE)}
        disabledReason={current === null ? unread : undefined}
        current={{ key: current ?? DEFAULT_MODEL, label: modelLabel(list, current) }}
        items={rows}
        onPick={(key) => void edits.setModel(key, current)}
      />
      {read.kind === "failed" && (
        <ReadLine read={read} waiting="" onRetry={() => requestRegistry("planetModels")} />
      )}
    </EditRow>
  );
}
