import {
  ANOMALY_CHIPS,
  anomalyPickRows,
  anomalySections,
  type AnomalyChip,
  type AnomalyPickRow,
} from "../../../../../lib/details/anomalyPicker";
import type { AnomalyChoice } from "../../../../../generated/AnomalyChoice";
import { t } from "../../../../../lib/i18n";
import { useAnomalyPickerStore } from "../../../../../store/bodies/anomalyPickerStore";
import { Icon } from "../../../../parts";
import type { PickerItem } from "../../picker/PickerMenu";
import type { PickerKind } from "../../picker/EntityPicker";
import { useTextMemo } from "../../../../../store/app/languageStore";

/** A category's row: its level, and one Add button. */
function anomalyItem(row: AnomalyPickRow): PickerItem {
  return {
    key: row.key,
    label: row.label,
    effects: row.effects,
    description: row.description,
    art: <Icon keys={[]} glyph="?" />,
    buttons: [
      {
        text: t("entity.picker.add"),
        label: t("entity.picker.add_named", { name: row.label }),
        title: t("entity.picker.add_named", { name: row.label }),
      },
    ],
  };
}

/** The anomaly picker, with the level chips and one row per category. */
export const ANOMALY_PICKER: PickerKind<AnomalyPickRow, AnomalyChip, AnomalyChoice> = {
  store: useAnomalyPickerStore,
  words: {
    name: "entity.anomaly_picker.name",
    searchName: "entity.anomaly_picker.search_name",
    placeholder: "entity.picker.search_name_placeholder",
    chipsName: "entity.anomaly_picker.chips_name",
    reading: "entity.anomaly_picker.reading",
    noneMatch: "entity.anomaly_picker.none_match",
    opener: {
      label: "entity.anomaly_picker.opener_label",
      title: "entity.anomaly_picker.opener_title",
      needsGameData: "entity.anomaly_picker.opener_needs_game_data",
    },
  },
  chips: ANOMALY_CHIPS,
  idPrefix: (target) => `ap-row-${target.key}`,
  useIsOpen: (target) => useAnomalyPickerStore((s) => s.target?.key === target.key),
  open: (target) => useAnomalyPickerStore.getState().open(target),
  useRows: (choices) =>
    useTextMemo(() => (choices === null ? null : anomalyPickRows(choices)), [choices]),
  sections: anomalySections,
  item: anomalyItem,
  onAdd: (row) => void useAnomalyPickerStore.getState().add(row),
};
