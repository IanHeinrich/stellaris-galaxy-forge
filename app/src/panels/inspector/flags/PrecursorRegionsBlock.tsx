import { EditButton } from "../../EditControls";
import type { SystemNode } from "../../../generated/SystemNode";
import { empireName, giveLinks, precursorOptions } from "../../../lib/empirePrecursors";
import { toCss } from "../../../lib/visual/color";
import { precursorColor } from "../../../lib/visual/precursorColors";
import {
  selectSystemsWithFlag,
  setPrecursorRegion,
  type FlagSends,
} from "../../../store/flagStore";
import { useEmpirePrecursors, useEmpirePrecursorStore } from "../../../store/empirePrecursorStore";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { useT } from "../../../store/languageStore";
import { useOpenedPrecursors } from "../../../store/precursors";
import { EditBlock, EditNote, ToggleField } from "../../EditField";

/**
 * One checkbox per precursor the galaxy had regions for, named and coloured as on the map, over
 * one system or several. Over several, a box is ticked where all are in the region and partly
 * ticked where some are, and a click on a partly ticked box puts the rest in. Each row selects
 * the whole region. Over one system, a link follows for each of its regions that a human empire
 * doesn't hold and could be given, its planet first sought in this system.
 */
export function PrecursorRegionsBlock({
  systems,
  sends = null,
}: {
  systems: readonly SystemNode[];
  /** What a change over several systems is sent through; `null` for one system. */
  sends?: FlagSends | null;
}) {
  const t = useT();
  const choices = useOpenedPrecursors();
  const read = useEmpirePrecursors();
  const countries = useGalaxyStore((s) => s.countries);
  if (choices.length === 0 || systems.length === 0) return null;
  const one = systems.length === 1;
  const nameOf = (id: number) => empireName(countries, id);
  const held = new Set(systems[0].flags.map((flag) => flag.name));
  const links =
    !one || read === null
      ? []
      : giveLinks(
          choices.filter((choice) => held.has(choice.key)).map((choice) => choice.key),
          read.empires,
          (country) => precursorOptions(choices, read, country, nameOf),
          nameOf,
        );
  return (
    <EditBlock title={t("flags.precursors.title")}>
      {choices.map((choice) => {
        const have = systems.filter((s) => s.flags.some((f) => f.name === choice.key)).length;
        return (
          <div key={choice.key} className="edit-wide precursor-region-row">
            <ToggleField
              label={
                one
                  ? choice.name
                  : t("flags.precursors.row_count", {
                      name: choice.name,
                      have,
                      total: systems.length,
                    })
              }
              lead={
                <span
                  className="swatch"
                  style={{ background: toCss(precursorColor(choice.index)) }}
                />
              }
              title={t(one ? "flags.precursors.toggle_one" : "flags.precursors.toggle_many", {
                name: choice.name,
              })}
              sends={have === systems.length ? "RemoveFlag" : "AddFlag"}
              checked={have === systems.length}
              mixed={have > 0 && have < systems.length}
              onChange={(on) => void setPrecursorRegion(systems, choice, on, sends)}
            />
            <button
              type="button"
              className="link"
              title={t("flags.precursors.select_title", { name: choice.name })}
              aria-label={t("flags.precursors.select_label", { name: choice.name })}
              onClick={() => void selectSystemsWithFlag(choice.key)}
            >
              {t("flags.select.short")}
            </button>
          </div>
        );
      })}
      {links.map((link) => (
        <EditNote key={`${link.country}/${link.precursor}`}>
          <EditButton
            sends="AddPrecursor"
            className="link"
            title={t("flags.precursors.give_title")}
            onClick={() =>
              useEmpirePrecursorStore
                .getState()
                .openBlock(link.country, nameOf(link.country), link.precursor, systems[0].id)
            }
          >
            {link.text} ✎
          </EditButton>
        </EditNote>
      ))}
    </EditBlock>
  );
}
