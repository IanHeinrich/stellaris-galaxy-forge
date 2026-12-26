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
import { useTextMemo } from "../../../../store/app/languageStore";
import { Icon } from "../../../parts";
import { civicCard } from "./civicCard";
import type { PickerItem } from "../picker/PickerMenu";
import type { PickerKind } from "../picker/EntityPicker";

/**
 * A civic's row: under its name what it needs, else that no reform can add it. The card has all
 * of that and what the civic does.
 */
function civicItem({ def, label, reasons }: CivicPickRow): PickerItem {
  const add = t("entity.picker.add_named", { name: label });
  const locked = def.locked ? [t("entity.civic_picker.locked")] : [];
  const line = reasons.length > 0 ? reasons.join(" · ") : locked[0];
  const start = def.start_effects ? [t("entity.civics.start_effects")] : [];
  const notes = [...reasons, ...locked, ...start];
  return {
    ...civicCard(def),
    key: def.key,
    note: notes.length === 0 ? undefined : notes.join("\n"),
    description: def.description,
    line: line !== undefined && <span className="dp-line">{line}</span>,
    art: <Icon keys={def.icon === null ? [] : [def.icon]} lazy />,
    buttons: [{ text: t("entity.picker.add"), label: add, title: add }],
  };
}

/** The Add civic picker: the civics that fit the empire, then the rest with what they need. */
export const CIVIC_PICKER: PickerKind<
  CivicPickRow,
  CivicChip,
  CivicView,
  undefined,
  GovernmentTarget
> = {
  store: useCivicPickerStore,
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
  useIsOpen: (target) => useCivicPickerStore((s) => s.target?.key === target.key),
  open: (target) => useCivicPickerStore.getState().open(target),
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
