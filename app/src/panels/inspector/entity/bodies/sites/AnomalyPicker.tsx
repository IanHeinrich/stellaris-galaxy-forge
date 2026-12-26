import {
  ANOMALY_CHIPS,
  anomalyPickRows,
  anomalySections,
  type AnomalyChip,
  type AnomalyPickRow,
} from "../../../../../lib/details/anomalyPicker";
import type { AnomalyChoice } from "../../../../../generated/AnomalyChoice";
import { useAnomalyPickerStore } from "../../../../../store/bodies/anomalyPickerStore";
import { Icon } from "../../../../parts";
import { addButton } from "../../picker/pickerItem";
import type { PickerItem } from "../../picker/PickerMenu";
import type { PickerKind } from "../../picker/EntityPicker";
import { useBodyTitle } from "../../picker/useBodyTitle";
import { useTextMemo } from "../../../../../store/app/languageStore";

/** A category's row: its level, and what a survey finds. */
function anomalyItem(row: AnomalyPickRow): PickerItem {
  return {
    key: row.key,
    label: row.label,
    category: row.level ?? undefined,
    tags: row.level === null ? [] : [row.level],
    effects: [],
    description: row.description,
    art: <Icon keys={[]} glyph="?" />,
    buttons: [addButton(row.label)],
  };
}

/** The anomaly picker, with the level chips and one row per category. */
export const ANOMALY_PICKER: PickerKind<AnomalyPickRow, AnomalyChip, AnomalyChoice> = {
  store: useAnomalyPickerStore,
  window: "one",
  useTitle: (target) => useBodyTitle(target, "entity.anomaly_picker.title"),
  words: {
    name: "entity.anomaly_picker.name",
    searchName: "entity.anomaly_picker.search_name",
    placeholder: "entity.anomaly_picker.placeholder",
    chipsName: "entity.anomaly_picker.chips_name",
    reading: "entity.anomaly_picker.reading",
    noneMatch: "entity.anomaly_picker.none_match",
    act: "entity.anomaly_picker.act",
    opener: {
      label: "entity.anomaly_picker.opener_label",
      title: "entity.anomaly_picker.opener_title",
      needsGameData: "entity.anomaly_picker.opener_needs_game_data",
    },
  },
  chips: ANOMALY_CHIPS,
  idPrefix: (target) => `ap-row-${target.key}`,
  useRows: (choices) =>
    useTextMemo(() => (choices === null ? null : anomalyPickRows(choices)), [choices]),
  sections: anomalySections,
  item: anomalyItem,
  onAdd: (row) => void useAnomalyPickerStore.getState().add(row),
};
