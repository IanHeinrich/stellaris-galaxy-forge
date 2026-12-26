import { bodyClassName } from "../../../../../lib/details/labels";
import type { PlanetEditAdapter } from "../../../../../lib/details/picker";
import {
  DEFAULT_LANDSCAPE,
  landscapeRows,
  LANDSCAPE_TITLE,
  LANDSCAPES_NEED_GAME_DATA,
  type LandscapeRow,
} from "../../../../../lib/details/planetLandscape";
import { valueOf } from "../../../../../lib/read";
import { useGameDataStore } from "../../../../../store/gameDataStore";
import { useT } from "../../../../../store/languageStore";
import { requestRegistry, useShownRegistry } from "../../../../../store/registryReads";
import { EditRow, PickerField } from "../../../../EditField";
import { ReadNote } from "../../../../ReadLine";
import { useUnread } from "./useUnread";
import type { IconPickerItem } from "../../../../IconPicker";
import { Icon } from "../../../../parts";

function item({ key, label, art }: LandscapeRow): IconPickerItem {
  return { key, label, icon: <Icon key={art} className="pl-landscape" keys={[art]} lazy /> };
}

/**
 * A body's landscape, `current` being its own where it has one, picked from the install's
 * landscapes and sent to `edits`.
 */
export function PlanetLandscapeField({
  edits,
  planetClass,
  current,
}: {
  edits: PlanetEditAdapter;
  planetClass: string;
  current: string | null;
}) {
  const t = useT();
  const read = useShownRegistry("planetLandscapes");
  const names = useGameDataStore((s) => s.names);
  const list = valueOf(read) ?? [];
  const rows = landscapeRows(list, planetClass, bodyClassName(planetClass, names), current);
  const shown = rows.find((row) => row.key === (current ?? DEFAULT_LANDSCAPE)) ?? rows[0];
  const unread = useUnread(read, LANDSCAPES_NEED_GAME_DATA, "details.landscape.reading");
  return (
    <>
      <EditRow label={t("entity.landscape.label")}>
        <PickerField
          label={t("entity.landscape.label")}
          title={t(LANDSCAPE_TITLE)}
          disabledReason={current === null ? unread : undefined}
          current={item(shown)}
          items={rows.map(item)}
          onPick={(key) => void edits.setLandscape(key, current)}
        />
      </EditRow>
      <ReadNote read={read} onRetry={() => requestRegistry("planetLandscapes")} />
    </>
  );
}
