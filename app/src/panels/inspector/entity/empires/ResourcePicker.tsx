import type { StrategicResourceView } from "../../../../generated/StrategicResourceView";
import {
  resourcePickRows,
  resourcePickSections,
  type ResourcePickRow,
} from "../../../../lib/empires/storedResources";
import { useTextMemo } from "../../../../store/app/languageStore";
import {
  useResourcePickerStore,
  type ResourceTarget,
} from "../../../../store/empires/resourcePickerStore";
import { addButton } from "../picker/pickerItem";
import type { PickerItem } from "../picker/PickerMenu";
import type { PickerKind } from "../picker/EntityPicker";
import { ResourceIcon } from "../ResourceIcon";

function resourceItem(row: ResourcePickRow): PickerItem {
  return {
    key: row.resource,
    label: row.name,
    effects: [],
    line: "",
    art: <ResourceIcon amount={row} />,
    buttons: [addButton(row.name)],
  };
}

/** The Add resource picker: the resources an empire's page does not show yet, a group per mod. */
export const RESOURCE_PICKER: PickerKind<
  ResourcePickRow,
  "All",
  StrategicResourceView,
  ResourceTarget
> = {
  store: useResourcePickerStore,
  words: {
    name: "entity.resource_picker.name",
    searchName: "entity.resource_picker.search_name",
    placeholder: "entity.picker.search_name_placeholder",
    chipsName: "entity.resource_picker.name",
    reading: "entity.resource_picker.reading",
    noneMatch: "entity.resource_picker.none_match",
    opener: {
      label: "entity.resource_picker.opener_label",
      title: "entity.resource_picker.opener_title",
      needsGameData: "entity.resource_picker.opener_needs_game_data",
    },
  },
  chips: [],
  idPrefix: (target) => `resource-pick-${target.key}`,
  useRows: (choices, target) =>
    useTextMemo(
      () => (choices === null ? null : resourcePickRows(choices, target.shown)),
      [choices, target.shown],
    ),
  sections: (rows, _chip, query) => resourcePickSections(rows, query),
  item: resourceItem,
  onAdd: (row) => useResourcePickerStore.getState().pick(row),
};
