import type { FleetSummary } from "../../../../generated/FleetSummary";
import { standsAlone } from "../../../../lib/details/fleets";
import { FleetPower } from "../../FleetPower";
import { capabilityFor, orderLabel } from "../../../../lib/entities";
import { entityName } from "../../../../lib/names";
import { useCountryName } from "../../../../store/browserRows";
import { useDetailsStore } from "../../../../store/detailsStore";
import { useCanEdit } from "../../../../store/fileSessionStore";
import { useGalaxyStore } from "../../../../store/galaxyStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useT } from "../../../../store/app/languageStore";
import { useOpenEntity } from "../../entity/useEntity";
import { Icon } from "../../../parts";
import { InspectorList } from "../../InspectorList";
import { byText } from "../../listFilter";
import { DrillRow, FocusButton, Section, Swatch } from "../../parts";
import { fleetGlyph, fleetIconKeys, shipRole, shipSizeChips } from "../../rows";
import { openOnOverview } from "../openOnOverview";
import { openRowMenu } from "../rowMenu";

function FleetIcon({ fleet }: { fleet: FleetSummary }) {
  const shipSizes = useGameDataStore((s) => s.shipSizes);
  const resourceIcons = useDetailsStore((s) => s.resourceIcons);
  return (
    <Icon
      className="fleet-icon"
      keys={fleetIconKeys(fleet, shipSizes, resourceIcons)}
      glyph={fleetGlyph(fleet, shipSizes)}
    />
  );
}

function FleetRow({ fleet, system }: { fleet: FleetSummary; system: number }) {
  const t = useT();
  const owner = useCountryName(fleet.owner);
  const names = useGameDataStore((s) => s.names);
  const opener = useOpenEntity();
  const editable = useCanEdit("edit_fleets") && standsAlone(fleet);
  const name = entityName("fleet", fleet);
  return (
    <DrillRow
      requires={capabilityFor("fleet")}
      onOpen={() => openOnOverview(() => opener.open({ kind: "fleet", id: fleet.id }, name))}
      onContextMenu={
        editable ? (e) => openRowMenu(e, { kind: "fleetRow", system, id: fleet.id }) : undefined
      }
    >
      <FleetIcon fleet={fleet} />
      <span>
        <span className="l1">
          <Swatch owner={fleet.owner} />
          {name}
        </span>
        <span className="l2" title={shipSizeChips(fleet, names)}>
          <span>
            {fleet.military ? t("counts.ship", { n: fleet.ships }) : shipRole(fleet, names)}
          </span>
          <FleetPower fleets={[fleet]} />
          {fleet.order !== null && <span>{orderLabel(fleet.order)}</span>}
          {owner !== null && <span>{owner}</span>}
        </span>
      </span>
      <FocusButton name={name} system={system} />
    </DrillRow>
  );
}

export function FleetSection({
  id,
  title,
  fleets,
  system,
}: {
  id: string;
  title: string;
  fleets: FleetSummary[];
  system: number;
}) {
  const t = useT();
  const countryName = useGalaxyStore((s) => s.countryName);
  if (fleets.length === 0) return null;
  return (
    <Section id={id} title={title} count={fleets.length}>
      <InspectorList
        id={id}
        items={fleets}
        itemKey={(fleet) => fleet.id}
        filter={{
          label: t("system.fleets.filter"),
          pick: byText((fleet) => [
            entityName("fleet", fleet),
            ...(fleet.owner === null ? [] : [countryName(fleet.owner)]),
          ]),
        }}
        row={(fleet) => <FleetRow fleet={fleet} system={system} />}
      />
    </Section>
  );
}
