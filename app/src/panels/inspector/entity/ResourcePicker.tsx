import type { StrategicResourceView } from "../../../generated/StrategicResourceView";
import { t } from "../../../lib/i18n";
import {
  resourcePickRows,
  resourcePickSections,
  type ResourcePickRow,
} from "../../../lib/storedResources";
import { useTextMemo } from "../../../store/languageStore";
import { useResourcePickerStore, type ResourceTarget } from "../../../store/resourcePickerStore";
import type { PickerItem } from "./PickerMenu";
import type { PickerKind } from "./PlanetPicker";
import { ResourceIcon } from "./ResourceIcon";

function resourceItem(row: ResourcePickRow): PickerItem {
  const add = t("entity.picker.add_named", { name: row.name });
  return {
    key: row.resource,
    label: row.name,
    effects: [],
    description: null,
    art: <ResourceIcon amount={row} />,
    buttons: [{ text: t("entity.picker.add"), label: add, title: add }],
  };
}

/** The Add resource picker: the resources an empire's page does not show yet, a group per mod. */
export const RESOURCE_PICKER: PickerKind<
  ResourcePickRow,
  "All",
  StrategicResourceView,
  undefined,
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
  useIsOpen: (target) => useResourcePickerStore((s) => s.target?.key === target.key),
  open: (target) => useResourcePickerStore.getState().open(target),
  useRows: (choices, target) =>
    useTextMemo(
      () => (choices === null ? null : resourcePickRows(choices.list, target.shown)),
      [choices, target.shown],
    ),
  sections: (rows, _chip, query) => resourcePickSections(rows, query),
  item: resourceItem,
  onAdd: (row) => useResourcePickerStore.getState().pick(row),
  useCard: (row) => (row === undefined ? undefined : { label: row.name, effects: [] }),
};
