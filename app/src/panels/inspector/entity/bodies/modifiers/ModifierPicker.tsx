import { useMemo } from "react";
import type { ModifierChoice } from "../../../../../generated/ModifierChoice";
import {
  daysFaultText,
  MODIFIER_CHIPS,
  modifierPickRows,
  modifierSections,
  systemModifierChips,
  type DaysFault,
  type ModifierChip,
  type ModifierPickRow,
} from "../../../../../lib/details/modifierPicker";
import { t } from "../../../../../lib/i18n";
import { chipLabel, type PickerTarget } from "../../../../../lib/details/picker";
import type { SystemModifierTarget } from "../../../../../lib/details/systemModifiers";
import { terraformCandidateTitle } from "../../../../../lib/details/terraform";
import { useGameDataStore } from "../../../../../store/gameDataStore";
import { useModifierPickerStore } from "../../../../../store/bodies/modifierPickerStore";
import { useSystemModifierPickerStore } from "../../../../../store/pickers/systemModifierPickerStore";
import { ModifierDuration } from "./ModifierDuration";
import { addButton } from "../../picker/pickerItem";
import type { PickerButton, PickerItem } from "../../picker/PickerMenu";
import { useBodyTitle } from "../../picker/useBodyTitle";
import { ModifierArt } from "./ModifierArt";
import type { PickerKind, PickerWords } from "../../picker/EntityPicker";
import { useT, useTextMemo } from "../../../../../store/app/languageStore";

/** A modifier a planet's picker offers. */
interface BodyModifierPickRow extends ModifierPickRow {
  /** What is wrong with the days it is to last, until when it can't be added. */
  waits?: DaysFault;
}

/** A row's Add button, for one planet or for several, which says how many it reaches. */
function modifierButton(row: BodyModifierPickRow): PickerButton {
  const button = heldOrAdd(row);
  if (row.held || row.waits === undefined) return button;
  return { ...button, title: daysFaultText(row.waits), disabled: true, saidByField: true };
}

function heldOrAdd(row: ModifierPickRow): PickerButton {
  if (row.lacking === null) {
    return addButton(row.label, {
      held: row.held ? t("entity.modifier_picker.planet_has_it") : null,
    });
  }
  if (row.held) {
    return {
      ...addButton(row.label, { held: t("entity.modifier_picker.all_selected_have_it") }),
      text: t("entity.modifier_picker.all_have_it"),
    };
  }
  return {
    ...addButton(row.label),
    text: t("entity.modifier_picker.add_to_count", { count: row.lacking }),
    title: t("entity.modifier_picker.add_to_lacking", { name: row.label }),
  };
}

/** A modifier's row: its icon in its frame, and its Add button. */
function modifierItem(row: ModifierPickRow, button: PickerButton): PickerItem {
  const view = row.choice.view;
  return {
    key: row.key,
    label: row.label,
    effects: row.effects,
    category: chipLabel(MODIFIER_CHIPS, row.choice.category),
    description: row.description,
    artClass: "pl-mod-icon",
    art: <ModifierArt icon={view.icon} frame={view.icon_frame} />,
    buttons: [button],
  };
}

/** The rows for the choices read; the body's class makes its terraforming candidate the usual one. */
function useModifierRows(
  choices: ModifierChoice[] | null,
  target: PickerTarget,
): BodyModifierPickRow[] | null {
  const planetClasses = useGameDataStore((s) => s.planetClasses);
  const candidates = useGameDataStore((s) => s.terraformCandidates);
  const usual =
    target.planetClass === null
      ? null
      : (planetClasses.get(target.planetClass)?.terraform_candidate ?? null);
  const waits = useModifierPickerStore((s) => (typeof s.days === "string" ? s.days : undefined));
  const rows = useTextMemo(
    () =>
      choices === null
        ? null
        : modifierPickRows(
            choices,
            target.modifiers,
            usual,
            (m) => terraformCandidateTitle(m, candidates),
            target.spread,
          ),
    [choices, target.modifiers, target.spread, usual, candidates],
  );
  return useMemo(
    () => (waits ? (rows?.map((row) => ({ ...row, waits })) ?? null) : rows),
    [rows, waits],
  );
}

/** What a planet's modifier picker says; a system's changes only what is a planet's. */
const MODIFIER_WORDS: PickerWords = {
  name: "entity.modifier_picker.name",
  searchName: "entity.modifier_picker.search_name",
  placeholder: "entity.modifier_picker.placeholder",
  chipsName: "entity.modifier_picker.chips_name",
  reading: "entity.modifier_picker.reading",
  noneMatch: "entity.modifier_picker.none_match",
  opener: {
    label: "entity.modifier_picker.opener_label",
    title: "entity.modifier_picker.opener_title",
    needsGameData: "entity.modifier_picker.opener_needs_game_data",
  },
};

/**
 * The modifier picker, with the category chips, how long the next add lasts where the body's
 * source can time a modifier, and one row per modifier.
 */
export const MODIFIER_PICKER: PickerKind<BodyModifierPickRow, ModifierChip, ModifierChoice> = {
  store: useModifierPickerStore,
  window: "stay",
  useTitle: (target) => useBodyTitle(target, "entity.modifier_picker.title"),
  words: MODIFIER_WORDS,
  chips: MODIFIER_CHIPS,
  idPrefix: (target) => `mp-row-${target.key}`,
  useRows: useModifierRows,
  sections: modifierSections,
  item: (row) => modifierItem(row, modifierButton(row)),
  onAdd(row) {
    if (!row.held) void useModifierPickerStore.getState().add(row);
  },
  useRowControls: () => ({
    underCard: useModifierPickerStore((s) => s.target?.edits.timedModifiers) && (
      <ModifierDuration />
    ),
  }),
};

/** A modifier a system's picker offers, with the system's name its Add button says. */
interface SystemModifierPickRow extends ModifierPickRow {
  system: string;
}

/** The rows for the choices read: none usual, each held where the system's own block adds it. */
function useSystemModifierRows(
  choices: ModifierChoice[] | null,
  target: SystemModifierTarget,
): SystemModifierPickRow[] | null {
  return useMemo(
    () =>
      choices === null
        ? null
        : modifierPickRows(choices, target.modifiers, null, () => "").map((row) => ({
            ...row,
            system: target.name,
          })),
    [choices, target.modifiers, target.name],
  );
}

const useSystemModifierChips = (rows: readonly SystemModifierPickRow[]) =>
  useMemo(() => systemModifierChips(rows), [rows]);

/**
 * The modifier picker on a scenario system's page, with a chip for each category the rows fall
 * in. Every add lasts for good.
 */
export const SYSTEM_MODIFIER_PICKER: PickerKind<
  SystemModifierPickRow,
  ModifierChip,
  ModifierChoice,
  SystemModifierTarget
> = {
  store: useSystemModifierPickerStore,
  window: "stay",
  useTitle: ({ name }) => useT()("entity.modifier_picker.title", { name }),
  words: {
    ...MODIFIER_WORDS,
    name: "entity.modifier_picker.system_name",
    opener: { ...MODIFIER_WORDS.opener, title: "entity.modifier_picker.system_opener_title" },
  },
  chips: useSystemModifierChips,
  idPrefix: (target) => `smp-row-${target.key}`,
  useRows: useSystemModifierRows,
  sections: modifierSections,
  item: (row) => {
    const held = t("entity.modifier_picker.system_has_it", { system: row.system });
    return modifierItem(row, addButton(row.label, { held: row.held ? held : null }));
  },
  onAdd(row) {
    if (!row.held) void useSystemModifierPickerStore.getState().add(row);
  },
};
