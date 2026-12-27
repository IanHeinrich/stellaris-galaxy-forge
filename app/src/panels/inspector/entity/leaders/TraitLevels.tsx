import type { TraitPickRow } from "../../../../lib/leaders/leaderTraits";
import { useT } from "../../../../store/app/languageStore";
import { useTraitPickerStore } from "../../../../store/leaders/traitPickerStore";
import { RadioButtons } from "../../../chrome/tools/RadioButtons";

/** The buttons that pick the level of `row`, which the card and the add then follow. */
export function TraitLevels({ row: { family, levels, view } }: { row: TraitPickRow }) {
  const t = useT();
  const setLevel = useTraitPickerStore((s) => s.setLevel);
  return (
    <RadioButtons
      label={t("entity.trait_picker.level_field")}
      value={view.key}
      onPick={(key) => setLevel(family, key)}
      choices={levels.map(({ key }, i) => ({
        value: key,
        label: t("entity.trait_picker.level", { level: String(i + 1) }),
      }))}
    />
  );
}
