import { useEffect } from "react";
import { chosenFlag } from "../../lib/brush/flagBrush";
import type { PrecursorChoice } from "../../lib/empires/precursors";
import { TOOL_OPTIONS } from "../../lib/toolCopy";
import { toCss } from "../../lib/visual/color";
import { precursorColor } from "../../lib/visual/precursorColors";
import { useT } from "../../store/app/languageStore";
import { useFlagPickerStore, type FlagChoiceTarget } from "../../store/pickers/flagPickerStore";
import { useOpenedPrecursors } from "../../store/precursors";
import { useToolStore } from "../../store/toolStore";
import { FLAG_CHOICE_PICKER } from "../inspector/flags/FlagPicker";
import { EntityPicker } from "../inspector/entity/picker/EntityPicker";

/** The picker choosing the flag the brush paints, which adds to no holder. */
const BRUSH_TARGET: FlagChoiceTarget = {
  key: "flag-brush",
  level: "system",
  choose: (name) => useToolStore.getState().setFlagName(name),
};

/** The opened save's precursor regions as swatches, the chosen one pressed. */
function RegionChoices({
  choices,
  flag,
}: {
  choices: readonly PrecursorChoice[];
  flag: string | null;
}) {
  const t = useT();
  const setFlag = useToolStore((s) => s.setFlagName);
  if (choices.length === 0) return null;
  return (
    <div
      className="segmented flag-choices"
      role="radiogroup"
      aria-label={t("chrome.flag_brush.regions")}
    >
      {choices.map((choice) => (
        <button
          key={choice.key}
          type="button"
          role="radio"
          aria-checked={flag === choice.key}
          aria-label={choice.name}
          title={choice.name}
          onClick={() => setFlag(choice.key)}
        >
          <span className="swatch" style={{ background: toCss(precursorColor(choice.index)) }} />
        </button>
      ))}
    </div>
  );
}

/**
 * The flag the Flag brush paints: the opened save's precursor regions first, the chosen one
 * named, and "Other flag…" for any system flag.
 */
export function FlagChoice() {
  const t = useT();
  const choices = useOpenedPrecursors();
  const flag = chosenFlag(
    useToolStore((s) => s.flagName),
    choices,
  );
  const open = FLAG_CHOICE_PICKER.useIsOpen(BRUSH_TARGET);
  // The picker is shared, so the brush's is closed with the options rather than left open unseen.
  useEffect(
    () => () => {
      const picker = useFlagPickerStore.getState();
      if (picker.target?.key === BRUSH_TARGET.key) picker.close();
    },
    [],
  );
  const region = choices.find((choice) => choice.key === flag);
  const { label, hint } = TOOL_OPTIONS.flag;
  return (
    <>
      <span className="tool-option" title={t(hint)}>
        {t(label)}
        <RegionChoices choices={choices} flag={flag} />
        {flag === null ? (
          <span className="muted">{t("chrome.flag_brush.none_chosen")}</span>
        ) : region ? (
          <span>{region.name}</span>
        ) : (
          <span className="mono">{flag}</span>
        )}
      </span>
      <div style={open ? { flexBasis: "100%" } : undefined}>
        <EntityPicker kind={FLAG_CHOICE_PICKER} target={BRUSH_TARGET} />
      </div>
    </>
  );
}
