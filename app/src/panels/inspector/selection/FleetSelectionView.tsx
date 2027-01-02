import { fleetKind, fleetsPower } from "../../../lib/details/fleets";
import { capabilityFor } from "../../../lib/entities";
import { entityName } from "../../../lib/names";
import { useT } from "../../../store/app/languageStore";
import { useDetailsStore } from "../../../store/detailsStore";
import { useCanEdit } from "../../../store/fileSessionStore";
import { moveFleetsToSystem } from "../../../store/fleetEdits";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { fleetEntry } from "../../../store/inspectorStore";
import { useSceneStore, type BodySelection } from "../../../store/sceneStore";
import { SystemBlock } from "../entity/megastructures/FleetEdits";
import { RemovalAction } from "../entity/RemovalAction";
import { FleetPower } from "../FleetPower";
import { PageHead } from "../PageHead";
import { SelectedList } from "./SelectedList";

/** Two or more fleets selected in a system's view: their power together, and moving or deleting them all. */
export function FleetSelectionView({ selection }: { selection: BodySelection }) {
  const { system, ids } = selection;
  const t = useT();
  const read = useDetailsStore((s) => s.details.get(system));
  const countries = useGalaxyStore((s) => s.countries);
  const countryName = useGalaxyStore((s) => s.countryName);
  const types = useGameDataStore((s) => s.countryTypes);
  const toggleFleets = useSceneStore((s) => s.toggleFleets);
  const edits = useCanEdit("edit_fleets");
  const fleetOf = (id: number) => read?.fleets_present.find((f) => f.id === id);
  const fleets = (read?.fleets_present ?? []).filter((f) => ids.includes(f.id));
  const busy = fleets.some(
    (f) => f.order !== null || f.heading !== undefined || fleetKind(f, countries, types) !== null,
  );
  return (
    <>
      <PageHead name={t("counts.fleet", { n: ids.length })} />
      {fleetsPower(fleets) !== null && (
        <div className="ins-line muted">
          <span>
            {t("details.fleets.total_power")} <FleetPower fleets={fleets} />
          </span>
        </div>
      )}
      {edits && (
        <SystemBlock
          several
          system={system}
          busy={busy}
          onPick={(to) => void moveFleetsToSystem(ids, system, to)}
        />
      )}
      <SelectedList
        id="bodies.fleets"
        title={t("selection.fleets.title")}
        ids={ids}
        requires={capabilityFor("fleet")}
        openTitle={t("selection.fleets.open")}
        nameOf={(id) => {
          const fleet = fleetOf(id);
          return fleet ? entityName("fleet", fleet) : `#${id}`;
        }}
        noteOf={(id) => {
          const fleet = fleetOf(id);
          if (fleet === undefined) return null;
          // A monster's fleets are often called what their country is.
          const whose = fleet.owner === null ? null : countryName(fleet.owner);
          const named = whose !== null && whose !== entityName("fleet", fleet);
          return (
            <>
              {named && `${whose} `}
              <FleetPower fleets={[fleet]} />
            </>
          );
        }}
        entryOf={fleetEntry}
        onDrop={(id) => toggleFleets(system, [id])}
      />
      {edits && <RemovalAction target={{ kind: "fleets", system, ids }} />}
    </>
  );
}
