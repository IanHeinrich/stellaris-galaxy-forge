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
import { addButton } from "../../picker/pickerItem";
import type { PickerItem } from "../../picker/PickerMenu";
import type { PickerKind } from "../../picker/EntityPicker";
import { useBodyTitle } from "../../picker/useBodyTitle";
import { SiteArt } from "./SiteArt";
import { useTextMemo } from "../../../../../store/app/languageStore";

/** A site type's row: its name, how many stages it has, how hard it starts, and whether only an event
 * makes one. */
function digSiteItem(row: DigSitePickRow): PickerItem {
  const eventOnly = row.choice.rolled ? undefined : t("details.dig_site.event_only");
  return {
    key: row.key,
    label: row.label,
    category: eventOnly,
    tags: eventOnly === undefined ? [] : [eventOnly],
    effects: row.effects,
    description: row.choice.description,
    artClass: "pl-mod-icon",
    art: <SiteArt />,
    buttons: [addButton(row.label)],
  };
}

/** The archaeological site picker, with the chips for how a site is found and one row per site type. */
export const DIG_SITE_PICKER: PickerKind<DigSitePickRow, DigSiteChip, DigSiteChoice> = {
  store: useDigSitePickerStore,
  window: "one",
  useTitle: (target) => useBodyTitle(target, "entity.dig_site_picker.title"),
  words: {
    name: "entity.dig_site_picker.name",
    searchName: "entity.dig_site_picker.search_name",
    placeholder: "entity.anomaly_picker.placeholder",
    chipsName: "entity.dig_site_picker.chips_name",
    reading: "entity.dig_site_picker.reading",
    noneMatch: "entity.dig_site_picker.none_match",
    act: "entity.dig_site_picker.act",
    opener: {
      label: "entity.dig_site_picker.opener_label",
      title: "entity.dig_site_picker.opener_title",
      needsGameData: "entity.dig_site_picker.opener_needs_game_data",
    },
  },
  chips: DIG_SITE_CHIPS,
  idPrefix: (target) => `ds-row-${target.key}`,
  useRows: (choices) =>
    useTextMemo(() => (choices === null ? null : digSitePickRows(choices)), [choices]),
  sections: digSiteSections,
  item: digSiteItem,
  onAdd: (row) => void useDigSitePickerStore.getState().add(row),
};
