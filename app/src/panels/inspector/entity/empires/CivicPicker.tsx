import type { CivicView } from "../../../../generated/CivicView";
import {
  CIVIC_CHIPS,
  civicPickRows,
  civicPickSections,
  type CivicChip,
  type CivicPickRow,
} from "../../../../lib/empires/government";
import { t } from "../../../../lib/i18n";
import { useCivicPickerStore } from "../../../../store/empires/civicPickerStore";
import type { GovernmentTarget } from "../../../../store/empires/governmentPicker";
import { useT, useTextMemo } from "../../../../store/app/languageStore";
import { useCountryName } from "../../../../store/browserRows";
import { Icon } from "../../../parts";
import { civicCard } from "./civicCard";
import { addButton } from "../picker/pickerItem";
import type { PickerItem } from "../picker/PickerMenu";
import type { PickerKind } from "../picker/EntityPicker";

/** A civic's row: what it does, and what it needs, else that no reform can add it. */
function civicItem({ def, label, reasons, brief, held }: CivicPickRow): PickerItem {
  const locked = def.locked ? [t("entity.civic_picker.locked")] : [];
  const line = brief.length > 0 ? brief.join(" · ") : locked[0];
  return {
    ...civicCard(def),
    key: def.key,
    unsure: true,
    warn: [...reasons, ...locked],
    note: def.start_effects ? t("entity.civics.start_effects") : undefined,
    description: def.description,
    tags: line === undefined ? [] : [line],
    art: <Icon keys={def.icon === null ? [] : [def.icon]} lazy />,
    buttons: [addButton(label, { held: held ? t("entity.civic_picker.has_it") : null })],
  };
}

/** The Add civic picker: the civics that fit the empire, then the rest with what they need. */
export const CIVIC_PICKER: PickerKind<CivicPickRow, CivicChip, CivicView, GovernmentTarget> = {
  store: useCivicPickerStore,
  window: "stay",
  useTitle({ country }) {
    const t = useT();
    const empire = useCountryName(country) ?? `#${country}`;
    return t("entity.civic_picker.title", { name: empire });
  },
  words: {
    name: "entity.civic_picker.name",
    searchName: "entity.civic_picker.search_name",
    placeholder: "entity.civic_picker.placeholder",
    chipsName: "entity.civic_picker.chips_name",
    reading: "entity.civic_picker.reading",
    noneMatch: "entity.civic_picker.none_match",
    opener: {
      label: "entity.civic_picker.opener_label",
      title: "entity.civic_picker.opener_title",
      needsGameData: "entity.civic_picker.opener_needs_game_data",
    },
  },
  chips: CIVIC_CHIPS,
  idPrefix: (target) => `civic-pick-${target.key}`,
  useRows: (choices, target) =>
    useTextMemo(
      () =>
        choices === null
          ? null
          : civicPickRows(target.view, new Map(choices.map((def) => [def.key, def]))),
      [choices, target.view],
    ),
  sections: civicPickSections,
  item: civicItem,
  onAdd: (row) => void useCivicPickerStore.getState().add(row),
};
