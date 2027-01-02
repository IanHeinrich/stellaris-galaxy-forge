import { kindAndId } from "../../../lib/names";
import type { FleetSummary } from "../../../generated/FleetSummary";
import {
  FLEET_KINDS,
  fleetIconKeys,
  fleetLabel,
  fleetsPower,
  markedPower,
  shownPower,
  standsAlone,
} from "../../../lib/details/fleets";
import { DRAG_HINTS } from "../../../lib/details/orbitIntent";
import type { Pt } from "../../../lib/geometry/pt";
import { ownerSwatch } from "../../../lib/empires/ownership";
import { capabilityFor } from "../../../lib/entities";
import { t } from "../../../lib/i18n";
import { fleetEntry, useInspectorStore } from "../../../store/inspectorStore";
import { useSceneStore } from "../../../store/sceneStore";
import type { MapTooltipLine } from "../../../store/mapChromeStore";
import type { Tip } from "../../layers/details/Hover";
import type { SystemContext } from "../context";
import { NO_MARKS } from "../drag";
import { FreeDrag } from "../freeDrag";
import {
  artOf,
  AT_ITS_POINT,
  drifted,
  FREE,
  movingTip,
  NO_STRUCTURE_CHANCE,
  NOTHING,
  opensPage,
  plateOf,
  STRUCTURE_ICON_PX,
  structureIn,
  type SceneStructure,
  type StructureKindRow,
  type StructureScene,
} from "./structure";

/** How wide a guardian's map icon is drawn, in screen pixels, whatever the zoom. */
export const GUARDIAN_ICON_PX = 32;

/** Whether `f` is drawn as a fleet: it stands in the system, and is no station but a guardian. */
function drawnAsFleet(f: FleetSummary): f is FleetSummary & { at: [number, number] } {
  return f.at !== undefined && standsAlone(f);
}

/**
 * Each fleet of the system at its point, as its ship size's icon with its owner's colour; one in
 * orbit goes with the body a preview moves. A guardian is larger, with its name on a plate.
 */
function fleets({ src, bodyById, base, editing, movedFleets }: StructureScene): SceneStructure[] {
  const shown = src.details?.fleets_present.filter(drawnAsFleet) ?? NOTHING;
  return shown.map((fleet) => {
    const boss = fleet.boss === true;
    const body = fleet.orbits === undefined ? undefined : bodyById.get(fleet.orbits);
    const was = body && base.bodies.find((b) => b.id === body.placement.id);
    const held = movedFleets?.get(fleet.id);
    const [x, y] = held
      ? [held.x, held.y]
      : ((body && drifted(fleet.at, body.placement, was)) ?? fleet.at);
    const art = artOf(fleet, {
      modelKey: null,
      iconKeys: fleetIconKeys(fleet, src.shipSizes, src.resourceIcons),
      iconPx: boss ? GUARDIAN_ICON_PX : STRUCTURE_ICON_PX,
      swatch:
        fleet.owner === null
          ? null
          : ownerSwatch(fleet.owner, src.ownership, src.countries, src.mapColors),
      chance: NO_STRUCTURE_CHANCE,
    });
    const plate = plateOf(fleet, {
      name: src.templateName(fleet, kindAndId("fleet", fleet.id)),
      named: boss,
      on: null,
      resources: NOTHING,
    });
    return {
      kind: "fleet",
      id: fleet.id,
      x,
      y,
      scale: 1,
      ...art,
      ...plate,
      art,
      plate,
      level: null,
      move: editing.fleets ? FREE : null,
      minPx: 0,
      ...AT_ITS_POINT,
      heading: fleet.heading && !held ? { x: fleet.heading[0], y: fleet.heading[1] } : null,
    };
  });
}

/** What a fleet's tooltip says under its name: what it is, whose, and its power where it fights. */
function fleetLines(ctx: SystemContext, id: number): MapTooltipLine[] {
  const fleet = ctx.details?.fleets_present.find((f) => f.id === id);
  if (!fleet) return [];
  return [
    ...(fleet.boss === true ? [t(FLEET_KINDS.guardian)] : []),
    ...(fleet.owner === null ? [] : [ctx.countryName(fleet.owner)]),
    ...(fleet.military ? [{ label: shownPower(fleet), value: "" }] : []),
  ];
}

/** The most fleets the tooltip of a count names. */
const TIP_FLEETS = 8;

/** Whose the fleets `ids` are, how many and their power together, then each by name with its power, the strongest first. */
function fleetGroupTip(ctx: SystemContext, ids: readonly number[]): Tip | null {
  const fleets = (ctx.details?.fleets_present ?? [])
    .filter((f) => ids.includes(f.id))
    .sort((a, b) => b.military_power - a.military_power);
  if (fleets.length === 0) return null;
  const { owner } = fleets[0];
  const name = owner === null ? t("details.fleets.neutral") : ctx.countryName(owner);
  const named = fleets.slice(0, TIP_FLEETS).map((f): MapTooltipLine => {
    const label = ctx.templateName(f, kindAndId("fleet", f.id));
    return f.military ? { label, value: shownPower(f) } : label;
  });
  const power = fleetsPower(fleets);
  const lines =
    power === null
      ? named
      : [{ label: t("details.fleets.total_power"), value: markedPower(power) }, ...named];
  const left = fleets.length - named.length;
  if (left > 0) lines.push(t("map.system.more_fleets", { count: String(left) }));
  lines.push(t("map.system.spread_fleets"));
  return {
    title: t("map.details.fleet_heading", { name, fleets: fleetLabel(fleets.length) }),
    lines,
  };
}

/** The fleets selected with fleet `id` in `system`, itself among them; none where it isn't selected. */
export function selectedFleets(system: number, id: number): readonly number[] {
  const selection = useSceneStore.getState().fleetSelection;
  return selection?.system === system && selection.ids.includes(id) ? selection.ids : NOTHING;
}

/**
 * The drag of fleet `id`, or null when it may not move. The fleets selected with it keep their
 * places about it. Its icon stands beside others about its
 * point, so it is held by its point, not where it was grabbed.
 */
function fleetDrag(
  frame: Pick<SystemContext, "id" | "structures" | "details">,
  id: number,
): FreeDrag | null {
  const system = frame.id;
  const shown = structureIn(frame, "fleet", id);
  if (system === null || shown?.move?.place !== "free") return null;
  const selected = selectedFleets(system, id);
  const others = (frame.details?.fleets_present ?? [])
    .filter(drawnAsFleet)
    .filter((f) => f.id !== id && selected.includes(f.id));
  const along = ({ x, y }: Pt) =>
    others.map((f) => ({ fleet: f.id, x: f.at[0] + x - shown.x, y: f.at[1] + y - shown.y }));
  return new FreeDrag({
    at: shown,
    marks: others.length > 0 ? NO_MARKS : { ...NO_MARKS, fleet: id },
    hint: DRAG_HINTS.fleet,
    intent: ({ point }) => ({
      kind: "moveFleet",
      system,
      fleet: id,
      ...point,
      ...(others.length > 0 && { along: along(point) }),
    }),
  });
}

/**
 * Spreads the fleets of count `id` out, so each can be picked and dragged, and opens the system's
 * page at the list they are in, the military one first.
 */
function openFleetList(ctx: SystemContext, _system: number, id: number): void {
  const group = structureIn(ctx, "fleet_group", id);
  const military = ctx.details?.fleets_present.some(
    (f) => f.military && group?.members?.includes(f.id),
  );
  useSceneStore.getState().spreadOut(group?.members ?? []);
  useInspectorStore.getState().showSystemSection(military ? "system.military" : "system.utility");
}

export const FLEET: StructureKindRow = {
  build: fleets,
  tip: (shown, ctx) => movingTip(shown, fleetLines(ctx, shown.id)),
  open: opensPage((_system, id, label) => fleetEntry(id, label)),
  pageNeeds: () => capabilityFor("fleet"),
  menu: (system, id) => ({ kind: "fleet", system, id }),
  drag: fleetDrag,
  plateTips: false,
};

/** A count of fleets: `groupFleets` makes it of the fleets drawn, so none is built from the sources. */
export const FLEET_GROUP: StructureKindRow = {
  build: () => NOTHING,
  tip: ({ members }, ctx) => (members ? fleetGroupTip(ctx, members) : null),
  open: openFleetList,
  pageNeeds: () => capabilityFor("fleet"),
  menu: () => null,
  drag: null,
  plateTips: false,
};
