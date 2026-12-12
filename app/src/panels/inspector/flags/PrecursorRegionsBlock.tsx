import type { SystemNode } from "../../../generated/SystemNode";
import { giveLinks, precursorOptions } from "../../../lib/empirePrecursors";
import { templateName } from "../../../lib/names";
import { toCss } from "../../../lib/visual/color";
import { precursorColor } from "../../../lib/visual/precursorColors";
import { useEmpirePrecursors, useEmpirePrecursorStore } from "../../../store/empirePrecursorStore";
import { setPrecursorRegion } from "../../../store/flagStore";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { useOpenedPrecursors } from "../../../store/precursors";
import { EditBlock, EditNote, ToggleField } from "../../EditField";

/**
 * One checkbox per precursor the galaxy had regions for, named and coloured as on the map, then
 * a link for each region the system is in that a human empire with no precursor could be given.
 */
export function PrecursorRegionsBlock({ system }: { system: SystemNode }) {
  const choices = useOpenedPrecursors();
  const read = useEmpirePrecursors();
  const countries = useGalaxyStore((s) => s.countries);
  if (choices.length === 0) return null;
  const held = new Set(system.flags.map((flag) => flag.name));
  const empireName = (id: number) => {
    const country = countries.get(id);
    return country === undefined ? `Empire #${id}` : templateName(country);
  };
  const links =
    read === null
      ? []
      : giveLinks(
          choices.filter((choice) => held.has(choice.key)).map((choice) => choice.key),
          read.empires,
          precursorOptions(choices, read.offers),
          empireName,
        );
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
