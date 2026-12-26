import type { SpeciesTraitView } from "../../../../generated/SpeciesTraitView";
import {
  SPECIES_TRAIT_CHIPS,
  speciesTraitPickRows,
  speciesTraitPickSections,
  type SpeciesTraitChip,
  type SpeciesTraitPickRow,
} from "../../../../lib/leaders/speciesTraits";
import { useTextMemo } from "../../../../store/app/languageStore";
import {
  useSpeciesTraitPickerStore,
  type SpeciesTraitTarget,
} from "../../../../store/leaders/traitPickerStore";
import type { PickerKind } from "../picker/EntityPicker";
import { speciesTraitCard } from "./traitCard";
import { TRAIT_WORDS, traitItem } from "./TraitPicker";

/** The Add trait picker on a species' page: every trait the game lists, those it offers the species first. */
export const SPECIES_TRAIT_PICKER: PickerKind<
  SpeciesTraitPickRow,
  SpeciesTraitChip,
  SpeciesTraitView,
  undefined,
  SpeciesTraitTarget
> = {
  store: useSpeciesTraitPickerStore,
  words: {
    ...TRAIT_WORDS,
    placeholder: "entity.civic_picker.placeholder",
    opener: { ...TRAIT_WORDS.opener, title: "entity.species_picker.opener_title" },
  },
  chips: SPECIES_TRAIT_CHIPS,
  idPrefix: (target) => `trait-pick-${target.key}`,
  useIsOpen: (target) => useSpeciesTraitPickerStore((s) => s.target?.key === target.key),
  open: (target) => useSpeciesTraitPickerStore.getState().open(target),
  useRows: (choices, { species }) =>
    useTextMemo(
      () => (choices === null ? null : speciesTraitPickRows(choices, species)),
      [choices, species],
    ),
  sections: speciesTraitPickSections,
  item: (row) => ({ ...traitItem(row), effects: row.effects }),
  onAdd: (row) => void useSpeciesTraitPickerStore.getState().add(row),
  useCard: (row) => row && { ...speciesTraitCard(row.view), effects: row.facts },
};
