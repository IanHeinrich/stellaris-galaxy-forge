import type { LeaderTraitView } from "../../../../generated/LeaderTraitView";
import { plainGameText } from "../../../../lib/gameText";
import { t, type MessageKey } from "../../../../lib/i18n";
import {
  TRAIT_CHIPS,
  traitLevelBy,
  traitPickRows,
  traitPickSections,
  type TraitChip,
  type TraitPickRow,
} from "../../../../lib/leaders/leaderTraits";
import { leaderName } from "../../../../lib/names";
import { useFileSessionStore } from "../../../../store/fileSessionStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useT, useTextMemo } from "../../../../store/app/languageStore";
import { useTraitPickerStore, type TraitTarget } from "../../../../store/leaders/traitPickerStore";
import { addButton } from "../picker/pickerItem";
import type { PickerItem } from "../picker/PickerMenu";
import type { PickerKind, PickerWords } from "../picker/EntityPicker";
import { TraitIcon } from "./TraitIcon";
import { TraitLevels } from "./TraitLevels";
import { traitCard } from "./traitCard";
import { useEmpireKind } from "../useEntity";

/** A trait's row in a picker, its icon and Add button; `held` says who has it already. */
export function traitItem(
  row: { label: string; view: Pick<LeaderTraitView, "key" | "description" | "icon"> },
  held: string | null,
): PickerItem {
  return {
    key: row.view.key,
    label: row.label,
    effects: [],
    description: row.view.description,
    artClass: "pl-mod-icon",
    art: <TraitIcon view={row.view} lazy />,
    buttons: [addButton(row.label, { held })],
  };
}

/** What an Add trait picker says. */
export const TRAIT_WORDS: PickerWords = {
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
};

const NO_DLCS: readonly string[] = [];

const HELD: Readonly<Record<"this" | "higher", MessageKey>> = {
  this: "entity.trait_picker.has_it",
  higher: "entity.trait_picker.has_higher",
};

/** A trait's row: what the level picked does, how many levels it has and what is against it. */
function leaderTraitItem(row: TraitPickRow): PickerItem {
  const { levels, view, held, tags } = row;
  const { sections = [] } = traitCard(view, row.leaderClass, row.empire);
  const last = String(levels.length);
  return {
    ...traitItem(row, held === null ? null : t(HELD[held])),
    key: row.family,
    unsure: true,
    effects: sections.flatMap(({ lines }) => lines.map(plainGameText)),
    tags: levels.length === 1 ? tags : [...tags, t("entity.trait_picker.levels", { last })],
  };
}

/** The Add trait picker: every trait a leader can be given, their class's first. */
export const TRAIT_PICKER: PickerKind<TraitPickRow, TraitChip, LeaderTraitView, TraitTarget> = {
  store: useTraitPickerStore,
  window: "stay",
  useTitle: ({ leader }) => useT()("entity.trait_picker.title", { name: leaderName(leader) }),
  words: TRAIT_WORDS,
  chips: TRAIT_CHIPS,
  idPrefix: (target) => `trait-pick-${target.key}`,
  useRows(choices, { leader, country }) {
    const empire = useEmpireKind(country);
    const classes = useGameDataStore((s) => s.leaderClasses);
    const levels = useTraitPickerStore((s) => s.levels);
    const dlcs = useFileSessionStore((s) => s.meta?.required_dlcs ?? NO_DLCS);
    return useTextMemo(
      () =>
        choices === null ? null : traitPickRows(choices, leader, empire, classes, levels, dlcs),
      [choices, leader, empire, classes, levels, dlcs],
    );
  },
  sections: traitPickSections,
  item: leaderTraitItem,
  names: ({ levels }) => levels.map((level) => level.name),
  onAdd: (row) => void useTraitPickerStore.getState().add(row),
  step(row, by) {
    const key = traitLevelBy(row, by);
    if (key !== null) useTraitPickerStore.getState().setLevel(row.family, key);
  },
  useRowControls: (row) => ({
    underName: row !== undefined && row.levels.length > 1 && <TraitLevels row={row} />,
  }),
  useCard: (row) => {
    if (row === undefined) return undefined;
    const card = traitCard(row.view, row.leaderClass, row.empire);
    const gain = row.view.gain_effect ? t("entity.trait_picker.gain_effect") : undefined;
    const notes = [card.note, gain].filter((note) => note !== undefined);
    return {
      ...card,
      category:
        row.otherClasses === null ? card.category : `${card.category} · ${row.otherClasses}`,
      warn: row.facts,
      note: notes.length === 0 ? undefined : notes.join("\n"),
    };
  },
};
