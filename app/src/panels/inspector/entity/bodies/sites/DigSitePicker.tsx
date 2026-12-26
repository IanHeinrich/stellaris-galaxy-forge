import type { DigSiteChoice } from "../../../../../generated/DigSiteChoice";
import {
  DIG_SITE_CHIPS,
  digSitePickRows,
  digSiteSections,
  type DigSiteChip,
  type DigSitePickRow,
} from "../../../../../lib/details/digSitePicker";
import { t } from "../../../../../lib/i18n";
import { useDigSitePickerStore } from "../../../../../store/bodies/digSitePickerStore";
import type { PickerItem } from "../../picker/PickerMenu";
import type { PickerKind } from "../../picker/EntityPicker";
import { SiteArt } from "./SiteArt";
import { useTextMemo } from "../../../../../store/app/languageStore";

/** A site type's row: its name, how many stages and how it is found, and one Add button. */
function digSiteItem(row: DigSitePickRow): PickerItem {
  return {
    key: row.key,
    label: row.label,
    effects: row.effects,
    description: row.choice.description,
    artClass: "pl-mod-icon",
    art: <SiteArt />,
    buttons: [
      {
        text: t("entity.picker.add"),
        label: t("entity.picker.add_named", { name: row.label }),
        title: t("entity.picker.add_named", { name: row.label }),
      },
    ],
  };
}

/** The archaeological site picker, with the chips for how a site is found and one row per site type. */
export const DIG_SITE_PICKER: PickerKind<DigSitePickRow, DigSiteChip, DigSiteChoice> = {
  store: useDigSitePickerStore,
  words: {
    name: "entity.dig_site_picker.name",
    searchName: "entity.dig_site_picker.search_name",
    placeholder: "entity.picker.search_name_placeholder",
    chipsName: "entity.dig_site_picker.chips_name",
    reading: "entity.dig_site_picker.reading",
    noneMatch: "entity.dig_site_picker.none_match",
    opener: {
      label: "entity.dig_site_picker.opener_label",
      title: "entity.dig_site_picker.opener_title",
      needsGameData: "entity.dig_site_picker.opener_needs_game_data",
    },
  },
  chips: DIG_SITE_CHIPS,
  idPrefix: (target) => `ds-row-${target.key}`,
  useIsOpen: (target) => useDigSitePickerStore((s) => s.target?.key === target.key),
  open: (target) => useDigSitePickerStore.getState().open(target),
  useRows: (choices) =>
    useTextMemo(() => (choices === null ? null : digSitePickRows(choices)), [choices]),
  sections: digSiteSections,
  item: digSiteItem,
  onAdd: (row) => void useDigSitePickerStore.getState().add(row),
};
