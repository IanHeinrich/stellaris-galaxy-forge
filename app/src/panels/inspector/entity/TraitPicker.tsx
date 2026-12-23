import type { LeaderTraitView } from "../../../generated/LeaderTraitView";
import { t } from "../../../lib/i18n";
import {
  TRAIT_CHIPS,
  traitPickRows,
  traitPickSections,
  type TraitChip,
  type TraitPickRow,
} from "../../../lib/leaderTraits";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useTextMemo } from "../../../store/languageStore";
import { useTraitPickerStore, type TraitTarget } from "../../../store/traitPickerStore";
import type { PickerItem } from "./PickerMenu";
import type { PickerKind } from "./PlanetPicker";
import { TraitIcon } from "./TraitIcon";
import { traitCard } from "./traitCard";
import { useEmpireKind } from "./useEntity";

function traitItem(row: TraitPickRow): PickerItem {
  const add = t("entity.picker.add_named", { name: row.label });
  return {
    key: row.view.key,
    label: row.label,
    effects: [],
    description: row.view.description,
    line: <span className="muted">{row.line}</span>,
    artClass: "pl-mod-icon",
    art: <TraitIcon view={row.view} lazy />,
    buttons: [{ text: t("entity.picker.add"), label: add, title: add }],
  };
}

/** The Add trait picker: every trait a leader can be given, their class's first. */
export const TRAIT_PICKER: PickerKind<
  TraitPickRow,
  TraitChip,
  LeaderTraitView,
  undefined,
  TraitTarget
> = {
  store: useTraitPickerStore,
  words: {
    name: "entity.trait_picker.name",
    searchName: "entity.trait_picker.search_name",
    placeholder: "entity.trait_picker.placeholder",
    chipsName: "entity.trait_picker.chips_name",
    reading: "entity.trait_picker.reading",
    noneMatch: "entity.trait_picker.none_match",
    opener: {
      label: "entity.trait_picker.opener_label",
      title: "entity.trait_picker.opener_title",
      needsGameData: "entity.trait_picker.opener_needs_game_data",
    },
  },
  chips: TRAIT_CHIPS,
  idPrefix: (target) => `trait-pick-${target.key}`,
  useIsOpen: (target) => useTraitPickerStore((s) => s.target?.key === target.key),
  open: (target) => useTraitPickerStore.getState().open(target),
  useRows(choices, { leader, country }) {
    const empire = useEmpireKind(country);
    const classes = useGameDataStore((s) => s.leaderClasses);
    return useTextMemo(
      () => (choices === null ? null : traitPickRows(choices.list, leader, empire, classes)),
      [choices, leader, empire, classes],
    );
  },
  sections: traitPickSections,
  item: traitItem,
  onAdd: (row) => void useTraitPickerStore.getState().add(row),
  useCard: (row) => {
    if (row === undefined) return undefined;
    const card = traitCard(row.view, row.leaderClass, row.empire);
    const gain = row.view.gain_effect ? t("entity.trait_picker.gain_effect") : undefined;
    const notes = [card.note, gain].filter((note) => note !== undefined);
    return {
      ...card,
      effects: row.facts,
      note: notes.length === 0 ? undefined : notes.join("\n"),
    };
  },
};
