import type { SystemNode } from "../../../generated/SystemNode";
import { giveLinks, precursorOptions } from "../../../lib/empirePrecursors";
import { templateName } from "../../../lib/names";
import { toCss } from "../../../lib/visual/color";
import { precursorColor } from "../../../lib/visual/precursorColors";
import {
  selectSystemsWithFlag,
  setPrecursorRegion,
  type FlagSends,
} from "../../../store/flagStore";
import { useEmpirePrecursors, useEmpirePrecursorStore } from "../../../store/empirePrecursorStore";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { useOpenedPrecursors } from "../../../store/precursors";
import { EditBlock, EditNote, ToggleField } from "../../EditField";

/**
 * One checkbox per precursor the galaxy had regions for, named and coloured as on the map, over
 * one system or several. Over several, a box is ticked where all are in the region and partly
 * ticked where some are, and a click on a partly ticked box puts the rest in. Each row selects
 * the whole region. Over one system, a link follows for each of its regions that a human empire
 * with no precursor could be given.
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
  const read = useEmpirePrecursors();
  const countries = useGalaxyStore((s) => s.countries);
  if (choices.length === 0 || systems.length === 0) return null;
  const one = systems.length === 1;
  const empireName = (id: number) => {
    const country = countries.get(id);
    return country === undefined ? `Empire #${id}` : templateName(country);
  };
  const held = new Set(systems[0].flags.map((flag) => flag.name));
  const links =
    !one || read === null
      ? []
      : giveLinks(
          choices.filter((choice) => held.has(choice.key)).map((choice) => choice.key),
          read.empires,
          precursorOptions(choices, read.offers),
          empireName,
        );
  return (
    <EditBlock title="Precursor regions">
      {choices.map((choice) => {
        const have = systems.filter((s) => s.flags.some((f) => f.name === choice.key)).length;
        return (
          <div key={choice.key} className="edit-wide precursor-region-row">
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
              Select
            </button>
          </div>
        );
      })}
      {links.map((link) => (
        <EditNote key={`${link.country}/${link.precursor}`}>
          <button
            type="button"
            className="link"
            title="Opens the empire's Precursor block with this precursor chosen"
            onClick={() =>
              useEmpirePrecursorStore
                .getState()
                .openBlock(link.country, empireName(link.country), link.precursor)
            }
          >
            {link.text} ✎
          </button>
        </EditNote>
      ))}
    </EditBlock>
  );
}
