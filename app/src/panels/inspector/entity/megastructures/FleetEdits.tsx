import { useMemo } from "react";
import type { FleetSummary } from "../../../../generated/FleetSummary";
import type { SystemDetails } from "../../../../generated/SystemDetails";
import { orbitPoint } from "../../../../lib/details/fleetMoves";
import { fleetKind } from "../../../../lib/details/fleets";
import { fleetFieldIntent, type PositionField } from "../../../../lib/details/orbitIntent";
import { moveFleetToSystem } from "../../../../store/fleetEdits";
import { useEditorStore } from "../../../../store/editorStore";
import { useGalaxyStore } from "../../../../store/galaxyStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { fleetEntry, useInspectorStore } from "../../../../store/inspectorStore";
import { sceneSystem } from "../../../../store/sceneStore";
import { useT } from "../../../../store/app/languageStore";
import { EditBlock, EditNote, EditRow, PickerField } from "../../../EditField";
import { useSystemBodyNamer } from "../../../useBodyName";
import { useGeometryEdit } from "../../useGeometryEdit";
import { PositionBlock } from "../PositionBlock";
import { SystemChoiceRow } from "../SystemChoiceRow";

const CENTRE = { x: 0, y: 0 };
/** The key of the Orbits row for a fleet in orbit of no planet or star. */
const NO_ORBIT = "none";
/** What `useInspectorStore`'s `reveal` calls a fleet's System field. */
export const FLEET_SYSTEM_FIELD = "fleet.system";

/**
 * Moves fleet `fleet`, named `name`, to system `to` and goes there with it: the system view, or on
 * the galaxy map the selected system with its ring, under the fleet's page.
 */
async function moveAndFollow(
  fleet: number,
  name: string,
  from: number | null,
  to: number,
): Promise<void> {
  const moved = await moveFleetToSystem(fleet, name, from, to);
  if (!moved || sceneSystem() !== null) return;
  void useEditorStore.getState().jumpTo(to);
  const label = useGalaxyStore.getState().systemName(to);
  useInspectorStore.getState().setRoot({ ref: { kind: "system", id: to }, label });
  useInspectorStore.getState().openFromMap(fleetEntry(fleet, name));
}

/** The system `fleet`, named `name`, stands in, moved to another picked by name. */
export function FleetSystemBlock({
  fleet,
  system,
  name,
}: {
  fleet: FleetSummary;
  system: number;
  name: string;
}) {
  const countries = useGalaxyStore((s) => s.countries);
  const types = useGameDataStore((s) => s.countryTypes);
  const busy =
    fleet.order !== null ||
    fleet.heading !== undefined ||
    fleetKind(fleet, countries, types) !== null;
  return (
    <SystemBlock
      system={system}
      busy={busy}
      onPick={(to) => void moveAndFollow(fleet.id, name, system, to)}
    />
  );
}

/** Moves fleet `fleet`, named `name`, which stands in no system and reads `place`, into one. */
export function HyperspaceBlock({
  fleet,
  place,
  name,
  busy,
}: {
  fleet: number;
  place: string;
  name: string;
  busy: boolean;
}) {
  return (
    <SystemBlock
      system={null}
      place={place}
      busy={busy}
      onPick={(to) => void moveAndFollow(fleet, name, null, to)}
    />
  );
}

/**
 * The System field of a fleet, or of `several`, that moves from `system`, or from none where it
 * reads `place`. A `busy` one has orders or a patrol to lose.
 */
export function SystemBlock({
  system,
  place,
  busy,
  several = false,
  onPick,
}: {
  system: number | null;
  place?: string;
  busy: boolean;
  several?: boolean;
  onPick: (to: number) => void;
}) {
  const t = useT();
  const systems = useGalaxyStore((s) => s.systems);
  const sought = useInspectorStore((s) => s.reveal === FLEET_SYSTEM_FIELD);
  const revealed = useInspectorStore((s) => s.revealed);
  const targets = useMemo(
    () => [...systems.keys()].filter((id) => id !== system),
    [systems, system],
  );
  return (
    <EditBlock title={t(several ? "selection.fleets.title" : "entity.fleet.title")}>
      <SystemChoiceRow
        system={system}
        place={place}
        targets={targets}
        title={t(several ? "selection.fleets.find_hint" : "entity.fleet.find_hint")}
        onSought={sought ? revealed : undefined}
        onPick={onPick}
      />
      {busy && (
        <EditNote>{t(several ? "selection.fleets.orders_go" : "entity.fleet.orders_go")}</EditNote>
      )}
    </EditBlock>
  );
}

/** Where `fleet` stands about its system's centre, and the planet, moon or star it orbits. */
export function FleetPosition({ fleet, details }: { fleet: FleetSummary; details: SystemDetails }) {
  const t = useT();
  const system = details.id;
  const named = useSystemBodyNamer(system);
  const { send, note } = useGeometryEdit(system);
  if (fleet.at === undefined) return null;
  const [x, y] = fleet.at;
  const commit = (field: PositionField, typed: number) =>
    send(({ frame }) => {
      const at = frame.details?.fleets_present.find((f) => f.id === fleet.id)?.at;
      if (at === undefined) return null;
      return fleetFieldIntent(system, fleet.id, { x: at[0], y: at[1] }, field, typed);
    });
  const orbit = (key: string) =>
    send(({ frame, layout }) => {
      const body = Number(key);
      const summary = frame.details?.planets.find((p) => p.id === body);
      const placed = layout.bodies.find((b) => b.id === body);
      if (summary === undefined || placed === undefined) return null;
      return { kind: "moveFleet", system, fleet: fleet.id, ...orbitPoint(summary, placed), body };
    });
  const leaveOrbit = () =>
    send(({ frame }) => {
      const at = frame.details?.fleets_present.find((f) => f.id === fleet.id)?.at;
      if (at === undefined) return null;
      return { kind: "moveFleet", system, fleet: fleet.id, x: at[0], y: at[1] };
    });
  const items = [
    { key: NO_ORBIT, label: t("entity.fleet.no_orbit") },
    ...details.planets.map((p) => ({ key: String(p.id), label: named(p.id) ?? `#${p.id}` })),
  ];
  const current = items.find((item) => item.key === String(fleet.orbits)) ?? items[0];
  return (
    <PositionBlock centre={CENTRE} at={{ x, y }} about="centre" onCommit={commit}>
      <EditRow label={t("core.field.orbits")}>
        <PickerField
          label={t("core.field.orbits")}
          title={t("entity.fleet.orbits_hint")}
          current={current}
          items={items}
          onPick={(key) => {
            if (key === current.key) return;
            if (key === NO_ORBIT) leaveOrbit();
            else orbit(key);
          }}
        />
      </EditRow>
      {note()}
    </PositionBlock>
  );
}
