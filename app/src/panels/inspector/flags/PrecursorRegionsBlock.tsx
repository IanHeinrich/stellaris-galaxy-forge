import type { SystemNode } from "../../../generated/SystemNode";
import { toCss } from "../../../lib/visual/color";
import { precursorColor } from "../../../lib/visual/precursorColors";
import { setPrecursorRegion } from "../../../store/flagStore";
import { useOpenedPrecursors } from "../../../store/precursors";
import { EditBlock, ToggleField } from "../../EditField";

/** One checkbox per precursor the galaxy had regions for, named and coloured as on the map. */
export function PrecursorRegionsBlock({ system }: { system: SystemNode }) {
  const choices = useOpenedPrecursors();
  if (choices.length === 0) return null;
  const held = new Set(system.flags.map((flag) => flag.name));
  return (
    <EditBlock title="Precursor regions">
      {choices.map((choice) => (
        <ToggleField
          key={choice.key}
          label={choice.name}
          lead={
            <span className="swatch" style={{ background: toCss(precursorColor(choice.index)) }} />
          }
          title={`Whether this system is in the ${choice.name} region`}
          checked={held.has(choice.key)}
          onChange={(on) => void setPrecursorRegion(system.id, choice.key, on)}
        />
      ))}
    </EditBlock>
  );
}
