import { chosenFlag } from "../../lib/brush/flagBrush";
import type { FlagPickRow } from "../../lib/flagPicker";
import type { PrecursorChoice } from "../../lib/precursors";
import { TOOL_OPTIONS } from "../../lib/toolCopy";
import { toCss } from "../../lib/visual/color";
import { precursorColor } from "../../lib/visual/precursorColors";
import { useFlagPickerStore, type FlagTarget } from "../../store/flagPickerStore";
import { useOpenedPrecursors } from "../../store/precursors";
import { useToolStore } from "../../store/toolStore";
import { FLAG_PICKER } from "../inspector/flags/FlagPicker";
import { PlanetPicker } from "../inspector/entity/PlanetPicker";

/**
 * What the brush's picker lists: system flags, none held. It has no holder of its own, so a typed
 * name is checked against the galaxy's flags instead.
 */
const BRUSH_TARGET: FlagTarget = {
  key: "flag-brush",
  holder: { kind: "galaxy" },
  level: "system",
  held: [],
  system: null,
};

/** The Add flag picker, choosing the flag the brush paints rather than adding one. */
const BRUSH_FLAG_PICKER: typeof FLAG_PICKER = {
  ...FLAG_PICKER,
  words: {
    ...FLAG_PICKER.words,
    name: "Choose a flag to paint",
    opener: {
      label: "Other flag…",
      title: "Choose any system flag to paint",
      needsGameData: "Load the game data to choose other flags",
    },
  },
  item(row: FlagPickRow) {
    const item = FLAG_PICKER.item(row);
    const refused = row.refusal === undefined || row.refusal !== null;
    return {
      ...item,
      label: row.free ? `Paint “${row.name}”` : row.name,
      buttons: [
        {
          text: "Paint",
          label: `Paint flag ${row.name}`,
          title: refused ? item.buttons[0].title : `Paint ${row.name}`,
          disabled: refused,
        },
      ],
    };
  },
  onAdd(row: FlagPickRow) {
    useToolStore.getState().setFlagName(row.name);
    useFlagPickerStore.getState().close();
  },
};

/** The opened save's precursor regions as swatches, the chosen one pressed. */
function RegionChoices({
  choices,
  flag,
}: {
  choices: readonly PrecursorChoice[];
  flag: string | null;
}) {
  const setFlag = useToolStore((s) => s.setFlagName);
  if (choices.length === 0) return null;
  return (
    <div className="segmented" role="radiogroup" aria-label="Precursor regions">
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
  const choices = useOpenedPrecursors();
  const flag = chosenFlag(
    useToolStore((s) => s.flagName),
    choices,
  );
  const open = BRUSH_FLAG_PICKER.useIsOpen(BRUSH_TARGET);
  const region = choices.find((choice) => choice.key === flag);
  const { label, hint } = TOOL_OPTIONS.flag;
  return (
    <>
      <span className="tool-option" title={hint}>
        {label}
        <RegionChoices choices={choices} flag={flag} />
        {flag === null ? (
          <span className="muted">none chosen</span>
        ) : region ? (
          <span>{region.name}</span>
        ) : (
          <span className="mono">{flag}</span>
        )}
      </span>
      <div style={open ? { flexBasis: "100%" } : undefined}>
        <PlanetPicker kind={BRUSH_FLAG_PICKER} target={BRUSH_TARGET} />
      </div>
    </>
  );
}
