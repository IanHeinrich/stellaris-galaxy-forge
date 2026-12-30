import type { PlacedSystem } from "../../generated/PlacedSystem";
import type { PlanetSummary } from "../../generated/PlanetSummary";
import { pickCard } from "../../lib/addSystem";
import type { SavedEntry } from "../../lib/addSystemRows";
import { missingLines } from "../../lib/savedSystems";
import { dayText, listed } from "../../lib/text";
import { useT } from "../../store/app/languageStore";
import { deleteSystem, exportSystem } from "../../store/pickers/savedSystemActions";
import { useSavedSystemsStore } from "../../store/pickers/savedSystemsStore";
import { planetsText } from "../addSystem/rowFacts";
import { usePlanetNames } from "../addSystem/usePlanetNames";
import { BrowseFact } from "../specialPicker/PickNotes";
import "./savedSystems.css";

/** What a saved system holds, when it was saved, what it needs, and what can be done with it. */
export function SavedFacts({
  entry,
  system,
  planets,
  keys,
}: {
  entry: SavedEntry;
  system: PlacedSystem | undefined;
  planets: readonly PlanetSummary[] | null;
  /** The rows listed, for the one beside it to be highlighted once it is deleted. */
  keys: readonly string[];
}) {
  const t = useT();
  const startRename = useSavedSystemsStore((s) => s.startRename);
  const named = usePlanetNames(system, planets);
  const { pick, name } = entry;
  const card = pickCard(pick.summary, name, undefined, { planets: named });
  // The star stands under the name, and the planets by name once they are shown.
  const said = new Set([t("edits.pick_card.star"), t("edits.pick_card.planets")]);
  const missing = missingLines(pick.missing);
  return (
    <>
      <div className="browse-facts">
        <BrowseFact label={t("edits.pick_card.planets")}>
          {named.length > 0 ? listed(named, "comma") : planetsText(pick.summary.planets)}
        </BrowseFact>
        {card.lines
          .filter((line) => !said.has(line.label))
          .map((line) => (
            <BrowseFact key={line.label} label={line.label}>
              {line.text}
            </BrowseFact>
          ))}
        <BrowseFact label={t("fields.saved_system.saved")}>
          {dayText(pick.saved, "always")}
        </BrowseFact>
        {missing.length > 0 && (
          <BrowseFact label={t("fields.saved_system.needs")}>
            {missing.map((line) => (
              <span key={line} className="saved-missing">
                {line}
              </span>
            ))}
          </BrowseFact>
        )}
      </div>
      <div className="saved-actions">
        <button type="button" onClick={() => startRename(pick.id, name)}>
          {t("fields.saved_system.rename")}
        </button>
        <button type="button" onClick={() => void exportSystem(entry)}>
          {t("fields.saved_system.export")}
        </button>
        <button type="button" onClick={() => void deleteSystem(entry, keys)}>
          {t("fields.saved_system.delete")}
        </button>
      </div>
    </>
  );
}
