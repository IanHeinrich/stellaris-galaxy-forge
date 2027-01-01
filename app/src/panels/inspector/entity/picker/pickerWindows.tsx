import type { ComponentType } from "react";
import type { PickerTarget, PickTarget } from "../../../../lib/details/picker";
import { choosesOnly } from "../../../../store/pickers/flagPickerStore";
import { KindBrowser } from "../../../browseDialog/KindBrowser";
import { FLAG_CHOICE_PICKER, FLAG_PICKER } from "../../flags/FlagPicker";
import { DEPOSIT_PICKER } from "../bodies/deposits/DepositPicker";
import { MODIFIER_PICKER, SYSTEM_MODIFIER_PICKER } from "../bodies/modifiers/ModifierPicker";
import { ANOMALY_PICKER } from "../bodies/sites/AnomalyPicker";
import { DIG_SITE_PICKER } from "../bodies/sites/DigSitePicker";
import { CIVIC_PICKER } from "../empires/CivicPicker";
import { RELIC_PICKER } from "../empires/RelicPicker";
import { LEADER_PICKER } from "../leaders/LeaderPicker";
import { SPECIES_TRAIT_PICKER } from "../leaders/SpeciesTraitPicker";
import { TRAIT_PICKER } from "../leaders/TraitPicker";
import type { PickerKind } from "./EntityPicker";

/** A picker's large window: what it draws while its store is open, and how it closes. */
export interface PickerWindow {
  Shown: ComponentType;
  useOpen: () => string | null;
  close: () => void;
}

/** The window of `kind`, or of the one `kindOf` gives for a target where they share its store. */
function pickerWindow<R, C extends string, T, G extends PickTarget = PickerTarget>(
  kind: PickerKind<R, C, T, G>,
  kindOf: (target: G) => PickerKind<R, C, T, G> = () => kind,
): PickerWindow {
  const { store } = kind;
  const close = () => store.getState().close();
  function Shown() {
    const target = store((s) => s.target);
    if (target === null) return null;
    const shown = kindOf(target);
    return (
      <KindBrowser
        key={target.key}
        kind={shown}
        target={target}
        mode={{ kind: shown.window ?? "stay" }}
        onClose={close}
      />
    );
  }
  return { Shown, useOpen: () => store((s) => s.target?.key ?? null), close };
}

/** Every picker that lists in a window. */
export const PICKER_WINDOWS: readonly PickerWindow[] = [
  pickerWindow(DEPOSIT_PICKER),
  pickerWindow(MODIFIER_PICKER),
  pickerWindow(SYSTEM_MODIFIER_PICKER),
  pickerWindow(ANOMALY_PICKER),
  pickerWindow(DIG_SITE_PICKER),
  pickerWindow(CIVIC_PICKER),
  pickerWindow(RELIC_PICKER),
  pickerWindow(LEADER_PICKER),
  pickerWindow(TRAIT_PICKER),
  pickerWindow(SPECIES_TRAIT_PICKER),
  pickerWindow(FLAG_PICKER, (target) => (choosesOnly(target) ? FLAG_CHOICE_PICKER : FLAG_PICKER)),
];
