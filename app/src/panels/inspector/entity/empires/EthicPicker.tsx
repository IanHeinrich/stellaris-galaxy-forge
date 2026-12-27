import type { EthicView } from "../../../../generated/EthicView";
import {
  ethicPickRows,
  ethicPickSections,
  type EthicPickRow,
} from "../../../../lib/empires/government";
import { useEthicPickerStore } from "../../../../store/empires/ethicPickerStore";
import type { GovernmentTarget } from "../../../../store/empires/governmentPicker";
import { useTextMemo } from "../../../../store/app/languageStore";
import { Icon } from "../../../parts";
import { addButton } from "../picker/pickerItem";
import type { PickerItem } from "../picker/PickerMenu";
import type { PickerKind } from "../picker/EntityPicker";

function ethicItem({ def, label, line, refusal }: EthicPickRow): PickerItem {
  return {
    key: def.key,
    label,
    category: def.source ?? undefined,
    effects: [],
    description: def.description,
    line,
    art: <Icon keys={def.icon === null ? [] : [def.icon]} lazy />,
    buttons: [addButton(label, { refused: refusal })],
  };
}

/** The Add ethic picker: every ethic the empire can take, the regular ones first. */
export const ETHIC_PICKER: PickerKind<EthicPickRow, "All", EthicView, GovernmentTarget> = {
  store: useEthicPickerStore,
  words: {
    name: "entity.ethic_picker.name",
    searchName: "entity.ethic_picker.search_name",
    placeholder: "entity.picker.search_name_placeholder",
    chipsName: "entity.ethic_picker.name",
    reading: "entity.ethic_picker.reading",
    noneMatch: "entity.ethic_picker.none_match",
    opener: {
      label: "entity.ethic_picker.opener_label",
      title: "entity.ethic_picker.opener_title",
      needsGameData: "entity.ethic_picker.opener_needs_game_data",
    },
  },
  chips: [],
  idPrefix: (target) => `ethic-pick-${target.key}`,
  useRows: (choices, target) =>
    useTextMemo(
      () =>
        choices === null
          ? null
          : ethicPickRows(target.view, new Map(choices.map((def) => [def.key, def]))),
      [choices, target.view],
    ),
  sections: (rows, _chip, query) => ethicPickSections(rows, query),
  item: ethicItem,
  onAdd: (row) => {
    if (row.refusal === null) void useEthicPickerStore.getState().add(row);
  },
};
