import { useEffect, useMemo } from "react";
import type { FleetSummary } from "../../../generated/FleetSummary";
import type { SystemDetails } from "../../../generated/SystemDetails";
import { FLEET_KINDS, fleetKind } from "../../../lib/details/fleets";
import { bodyName } from "../../../lib/details/labels";
import { polarAbout, rounded } from "../../../lib/details/orbits";
import { openSystem } from "../../../store/commands";
import { useDetailsStore } from "../../../store/detailsStore";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useInspectorStore, type Entry } from "../../../store/inspectorStore";
import { useT } from "../../../store/languageStore";
import { Chip } from "../../parts";
import { LinkRow, Properties, PropertyRow } from "../parts";
import { shipSizeChips } from "../rows";
import { EntityView } from "./EntityView";
import { openBody } from "./openBody";
import { CountryRow } from "./PlanetColony";
import { useEntityView } from "./useEntity";

/** The path of a fleet's `System` fact among its Overview facts, joined with `/`. */
const SYSTEM_FACT = "movement_manager/coordinate/origin";
const ROOT: readonly string[] = [];

/** The system the core says fleet `id` is in; null for a station, and for a fleet between two. */
function useFleetSystem(id: number): number | null {
  const addr = useMemo(() => ({ kind: "fleet" as const, id }), [id]);
  const { value } = useEntityView(addr, ROOT);
  const fact = value?.overview.find((f) => f.path?.join("/") === SYSTEM_FACT);
  return fact?.link?.kind === "system" ? fact.link.id : null;
}

/** Whether `fleet` is a guardian or a monster. */
function KindChip({ fleet }: { fleet: FleetSummary }) {
  const t = useT();
  const countries = useGalaxyStore((s) => s.countries);
  const types = useGameDataStore((s) => s.countryTypes);
  const kind = fleetKind(fleet, countries, types);
  return kind === null ? null : <Chip>{t(FLEET_KINDS[kind])}</Chip>;
}

/** Whose `fleet` is, where it stands in its system, and the ships in it. */
function FleetFacts({ fleet, details }: { fleet: FleetSummary; details: SystemDetails }) {
  const t = useT();
  const systemName = useGalaxyStore((s) => s.systemName);
  const names = useGameDataStore((s) => s.names);
  const system = details.id;
  const place = fleet.at && polarAbout({ x: fleet.at[0], y: fleet.at[1] }, { x: 0, y: 0 });
  const body = details.planets.find((p) => p.id === fleet.orbits);
  return (
    <Properties>
      {fleet.owner !== null && <CountryRow label={t("core.field.owner")} id={fleet.owner} />}
      <LinkRow
        label={t("core.field.system")}
        title={t("entity.common.open_system_page")}
        onOpen={() => openSystem(system)}
      >
        {systemName(system)}
      </LinkRow>
      {place && (
        <>
          <PropertyRow
            label={t("core.field.distance")}
            title={t("entity.position.distance_title.centre")}
          >
            {rounded(place.radius)}
          </PropertyRow>
          <PropertyRow
            label={t("inspector.radius_angle.angle")}
            title={t("entity.position.angle_title.centre")}
          >
            {`${Math.round(place.angle) % 360}°`}
          </PropertyRow>
        </>
      )}
      {body && (
        <LinkRow
          label={t("core.field.orbits")}
          title={t("entity.about.open_orbited")}
          onOpen={() => openBody(system, body.id, bodyName(body, names))}
        >
          {bodyName(body, names)}
        </LinkRow>
      )}
      {fleet.ship_sizes.length > 0 && (
        <PropertyRow label={t("core.field.ships")}>{shipSizeChips(fleet, names)}</PropertyRow>
      )}
    </Properties>
  );
}

function FleetOverview({ entry, id }: { entry: Entry; id: number }) {
  const system = useFleetSystem(id);
  const request = useDetailsStore((s) => s.request);
  const version = useDetailsStore((s) => s.version);
  const details = useDetailsStore((s) => (system === null ? undefined : s.details.get(system)));
  useEffect(() => {
    if (system !== null) request([system]);
  }, [system, request, version]);
  const fleet = details?.fleets_present.find((f) => f.id === id);
  if (!details || !fleet) return <EntityView entry={entry} />;
  return (
    <EntityView
      entry={entry}
      chips={<KindChip fleet={fleet} />}
      fields={<FleetFacts fleet={fleet} details={details} />}
      hidden={[SYSTEM_FACT]}
    />
  );
}

/**
 * A fleet: whose it is, where it stands and its ships, then what the core reads of it. A station
 * and every other tab have the generic entity view.
 */
export function FleetView({ entry }: { entry: Entry }) {
  const tab = useInspectorStore((s) => s.tab);
  if (tab !== "overview" || entry.ref.kind !== "fleet") return <EntityView entry={entry} />;
  return <FleetOverview entry={entry} id={entry.ref.id} />;
}
