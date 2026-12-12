import type { SystemNode } from "../../../generated/SystemNode";
import { toCss } from "../../../lib/visual/color";
import { precursorColor } from "../../../lib/visual/precursorColors";
import {
  selectSystemsWithFlag,
  setPrecursorRegion,
  type FlagSends,
} from "../../../store/flagStore";
import { useOpenedPrecursors } from "../../../store/precursors";
import { EditBlock, EditRow, ToggleField } from "../../EditField";

/**
 * One checkbox per precursor the galaxy had regions for, named and coloured as on the map, over
 * one system or several. Over several, a box is ticked where all are in the region and partly
 * ticked where some are, and a click on a partly ticked box puts the rest in. Each row selects
 * the whole region.
 */
export function PrecursorRegionsBlock({
  systems,
  sends = null,
}: {
  systems: readonly SystemNode[];
  /** What a change over several systems is sent through; `null` for one system. */
  sends?: FlagSends | null;
}) {
  const choices = useOpenedPrecursors();
  if (choices.length === 0 || systems.length === 0) return null;
  const one = systems.length === 1;
  return (
    <EditBlock title="Precursor regions">
      {choices.map((choice) => {
        const have = systems.filter((s) => s.flags.some((f) => f.name === choice.key)).length;
        return (
          <EditRow key={choice.key} label="">
            <span>
              <ToggleField
                label={one ? choice.name : `${choice.name} · ${have} of ${systems.length}`}
                lead={
                  <span
                    className="swatch"
                    style={{ background: toCss(precursorColor(choice.index)) }}
                  />
                }
                title={
                  one
                    ? `Whether this system is in the ${choice.name} region`
                    : `Whether these systems are in the ${choice.name} region`
                }
                checked={have === systems.length}
                mixed={have > 0 && have < systems.length}
                onChange={(on) => void setPrecursorRegion(systems, choice, on, sends)}
              />
              <button
                type="button"
                className="link"
                title={`Select every system in the ${choice.name} region`}
                aria-label={`Select the ${choice.name} region`}
                onClick={() => void selectSystemsWithFlag(choice.key)}
              >
                Select region
              </button>
            </span>
          </EditRow>
        );
      })}
    </EditBlock>
  );
}
