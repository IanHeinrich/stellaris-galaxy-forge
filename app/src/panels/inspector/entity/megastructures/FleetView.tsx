import { useEffect, useMemo } from "react";
import type { Fact } from "../../../../generated/Fact";
import type { FleetSummary } from "../../../../generated/FleetSummary";
import type { SystemDetails } from "../../../../generated/SystemDetails";
import {
  FLEET_KINDS,
  fleetKind,
  formatPower,
  standsAlone,
  systemOfFleet,
} from "../../../../lib/details/fleets";
import { bodyName } from "../../../../lib/details/labels";
import { polarAbout, rounded } from "../../../../lib/details/orbits";
import { orderLabel } from "../../../../lib/entities";
import { messageText } from "../../../../lib/i18n";
import { valueOf } from "../../../../lib/read";
import { capitalised, keyWords } from "../../../../lib/text";
import { openSystem } from "../../../../store/commands";
import { useDetailsStore } from "../../../../store/detailsStore";
import { useCanEdit } from "../../../../store/fileSessionStore";
import { useGalaxyStore } from "../../../../store/galaxyStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useInspectorStore, type Entry } from "../../../../store/inspectorStore";
import { useT } from "../../../../store/app/languageStore";
import { usePage } from "../../../../store/pages/usePage";
import { Chip } from "../../../parts";
import { useNamed } from "../../../useNamed";
import { LinkRow, Properties, PropertyRow } from "../../parts";
import { shipSizeChips } from "../../rows";
import { EntityView } from "../EntityView";
import { FleetPosition, FleetSystemBlock, SystemBlock } from "./FleetEdits";
import { openBody } from "../bodies/openBody";
import { CountryRow } from "../RowParts";
import { RemovalAction } from "../RemovalAction";

/** The path of a fleet's `System` fact among its Overview facts, joined with `/`. */
const SYSTEM_FACT = "movement_manager/coordinate/origin";
const ROOT: readonly string[] = [];

/** A fleet in no system: on its way between two, or missing in action. */
interface Hyperspace {
  /** What its System field reads. */
  place: string;
  /** Whether it has an order. */
  busy: boolean;
}

/**
 * The system the core says fleet `id` is in, or its place in hyperspace; null for a station but a
 * guardian that is one. While an edit has it read again, it is the system last known to hold it, so
 * the page keeps its fields.
 */
function useFleetPlace(id: number): number | Hyperspace | null {
  const addr = useMemo(() => ({ kind: "fleet" as const, id }), [id]);
  const value = valueOf(usePage("view", { addr, path: ROOT }));
  const held = useDetailsStore((s) => systemOfFleet(s.details, id));
  if (value === null) return held;
  const fact = value.overview.find((f) => f.path?.join("/") === SYSTEM_FACT);
  if (fact === undefined) return null;
  if (fact.link !== null) return fact.link.id;
  const busy = value.overview.some((f) => f.path?.[0] === "current_order");
  return { place: messageText(fact.value), busy };
}

/** Whether `fleet` is a guardian or a monster. */
function KindChip({ fleet }: { fleet: FleetSummary }) {
  const t = useT();
  const countries = useGalaxyStore((s) => s.countries);
  const types = useGameDataStore((s) => s.countryTypes);
  const kind = fleetKind(fleet, countries, types);
  return kind === null ? null : <Chip>{t(FLEET_KINDS[kind])}</Chip>;
}

/**
 * Whose `fleet` is, where it stands in its system, and the ships in it. A page with fields for its
 * `place` leaves its distance and angle to them.
 */
function FleetFacts({
  fleet,
  details,
  placed,
}: {
  fleet: FleetSummary;
  details: SystemDetails;
  placed: boolean;
}) {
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
      {place && !placed && (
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

/** Plain words for the ship class `key`, such as `shipclass_military`. */
const shipClassWords = (key: string) => keyWords(key.replace(/^shipclass_/, ""));
/** The key the game names the fleet stance `key` by. */
const stanceName = (key: string) => `FLEET_STANCE_${key.toUpperCase()}`;

/** Words for the facts the core gives of fleet `id` as the save's own keys and long numbers. */
function useFleetWords(id: number): (fact: Fact) => string {
  const addr = useMemo(() => ({ kind: "fleet" as const, id }), [id]);
  const view = valueOf(usePage("view", { addr, path: ROOT }));
  const textAt = (key: string) => {
    const fact = view?.overview.find((f) => f.path?.[0] === key);
    return fact === undefined ? "" : messageText(fact.value);
  };
  const [shipClass, stance] = [textAt("ship_class"), textAt("fleet_stance")];
  const named = useNamed([shipClass, stance && stanceName(stance)], () => "");
  const words = new Map<string, (text: string) => string>([
    ["ship_class", (text) => named(text) || shipClassWords(text)],
    ["fleet_stance", (text) => named(stanceName(text)) || keyWords(text)],
    ["current_order", (text) => capitalised(orderLabel(text))],
    ["military_power", (text) => formatPower(Number(text))],
    ["hit_points", (text) => formatPower(Number(text))],
  ]);
  return (fact) => {
    const text = messageText(fact.value);
    return words.get(fact.path?.[0] ?? "")?.(text) ?? text;
  };
}

function FleetOverview({ entry, id }: { entry: Entry; id: number }) {
  const t = useT();
  const read = useFleetWords(id);
  const editable = useCanEdit("edit_fleets");
  const place = useFleetPlace(id);
  const system = typeof place === "number" ? place : null;
  const request = useDetailsStore((s) => s.request);
  const version = useDetailsStore((s) => s.version);
  const details = useDetailsStore((s) => (system === null ? undefined : s.details.get(system)));
  useEffect(() => {
    if (system !== null) request([system]);
  }, [system, request, version]);
  if (editable && typeof place === "object" && place !== null) {
    return (
      <>
        <EntityView
          entry={entry}
          fields={<SystemBlock fleet={id} system={null} name={entry.label} {...place} />}
          hidden={[SYSTEM_FACT]}
          read={read}
        />
        <RemovalAction target={{ kind: "fleet", system: null, id, name: entry.label }} />
      </>
    );
  }
  const fleet = details?.fleets_present.find((f) => f.id === id);
  if (!details || !fleet) return <EntityView entry={entry} read={read} />;
  const edits = editable && standsAlone(fleet);
  return (
    <>
      <EntityView
        entry={entry}
        chips={<KindChip fleet={fleet} />}
        fields={
          <>
            {edits && (
              <>
                <FleetSystemBlock fleet={fleet} system={details.id} name={entry.label} />
                <FleetPosition fleet={fleet} details={details} />
                <div className="edit-block-title ins-about">{t("entity.common.about")}</div>
              </>
            )}
            <FleetFacts fleet={fleet} details={details} placed={edits} />
          </>
        }
        hidden={[SYSTEM_FACT]}
        read={read}
      />
      {edits && (
        <RemovalAction target={{ kind: "fleet", system: details.id, id, name: entry.label }} />
      )}
    </>
  );
}

/**
 * A fleet: its system and its place there to edit, whose it is and its ships, then what the core
 * reads of it. One in hyperspace has only its system to edit. A station and every other tab have the
 * generic entity view.
 */
export function FleetView({ entry }: { entry: Entry }) {
  const tab = useInspectorStore((s) => s.tab);
  if (tab !== "overview" || entry.ref.kind !== "fleet") return <EntityView entry={entry} />;
  return <FleetOverview entry={entry} id={entry.ref.id} />;
}
