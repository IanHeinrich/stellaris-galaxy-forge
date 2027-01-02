import type { StructureSpawn } from "../../../generated/StructureSpawn";
import type { CapabilityFlag } from "../../../lib/capabilities";
import {
  DRAG_HINTS,
  type LayoutOverride,
  type SceneEditing,
} from "../../../lib/details/orbitIntent";
import type { BodyPlacement, SystemLayout } from "../../../lib/details/orbits";
import type { ResourceRow } from "../../../lib/details/resources";
import type { Pt } from "../../../lib/geometry/pt";
import { t } from "../../../lib/i18n";
import type { MegastructureMove } from "../../../lib/megastructures/megastructureMoves";
import { planetScale, type StructureLook } from "../../../lib/megastructures/structures";
import { useInspectorStore, type Entry } from "../../../store/inspectorStore";
import type { ContextTarget } from "../../../store/mapChromeStore";
import type { Tip } from "../../layers/details/Hover";
import type { SceneBody } from "../bodies";
import type { SystemContext } from "../context";
import type { Drag } from "../drag";
import type { SystemSources } from "../sources";

/**
 * What a structure the scene draws is: a megastructure row, a starbase, an ambient object a
 * scenario system's own block places, a fleet that is no station, by its own id, or several
 * fleets of one owner shown as one icon, by the lowest id among them.
 */
export type StructureKind =
  "megastructure" | "starbase" | "ambient_object" | "fleet" | "fleet_group";

/** How wide a structure's map icon is drawn, in screen pixels, whatever the zoom. */
export const STRUCTURE_ICON_PX = 22;

/** What a scenario leaves to chance about a megastructure or a starbase; a save leaves nothing. */
export interface StructureChance {
  /** The game may not place it: it is written under a condition, or in a body the game may not place. */
  readonly mayNotSpawn: boolean;
  /**
   * The game places it at random when a new game starts: it stands in at a typical spot, faint,
   * and is not picked.
   */
  readonly random: boolean;
}

/** What a structure's sprite and halo are drawn from. */
export interface StructureArt {
  /** The model's texture key; null where only the map icon is drawn. */
  readonly modelKey: string | null;
  /** The map icon drawn in place of a model the game data does not know or that cannot be baked. */
  readonly iconKeys: readonly string[];
  /** How wide that icon is drawn, in screen pixels. */
  readonly iconPx: number;
  /** The colour of the owner's mark at its icon's corner; null for a structure that shows none. */
  readonly swatch: number | null;
  /** What its source leaves to chance, each drawn as a marker. */
  readonly chance: StructureChance;
}

/** What a structure's name plate shows. */
export interface StructurePlate {
  /** What its tooltip and its name plate call it. */
  readonly name: string;
  /** Whether its name shows on a plate as well as in its tooltip. */
  readonly named: boolean;
  /**
   * The body it stands on, under whose plate its own goes; null where it stands alone or is drawn
   * off its body.
   */
  readonly on: number | null;
  /** What it produces each month, per resource, as the Details layer shows it under its plate. */
  readonly resources: readonly ResourceRow[];
}

/**
 * A megastructure or starbase, drawn from the game's model at its point: on the body it is tied
 * to, where that body is drawn now, else where its source puts it. `art` and `plate` are the same
 * objects while what they hold is, so a layer tells a structure that only moved by identity.
 */
export interface SceneStructure extends StructureArt, StructurePlate {
  readonly kind: StructureKind;
  readonly id: number;
  /** Where the model's origin stands, its type's offset included, in save units. */
  readonly x: number;
  readonly y: number;
  readonly art: StructureArt;
  readonly plate: StructurePlate;
  /** How many times its placement's size the model is drawn: more than 1 on a planet it grows with. */
  readonly scale: number;
  /** Its starbase level as the Station section names it; null for a megastructure. */
  readonly level: string | null;
  /** How a drag moves it, where the source may be edited; null for a starbase or a source that may not. */
  readonly move: MegastructureMove | null;
  /** The fewest screen pixels across its model is drawn; 0 for one drawn at its own size alone. */
  readonly minPx: number;
  /**
   * How far off its point it is drawn, in screen pixels right and down, where it is one of a group
   * of fleets about that point; `drawnPoint` gives where that is.
   */
  readonly fan: Pt;
  /** Where a fleet on its way is heading, in save units; null for one that stands still. */
  readonly heading: Pt | null;
  /** The fleets a `fleet_group` stands for, whose number shows beside it; null for any other kind. */
  readonly members: readonly number[] | null;
  /** The power of a `fleet_group`'s fleets together, under its number; null where none fights. */
  readonly power: string | null;
}

/** The map icon of a structure that shows no owner's mark. */
export const PLAIN_ICON = { iconPx: STRUCTURE_ICON_PX, swatch: null } as const;
/** A structure drawn at its own point, that stands for itself and heads nowhere. */
export const AT_ITS_POINT: Pick<SceneStructure, "fan" | "heading" | "members" | "power"> = {
  fan: Object.freeze({ x: 0, y: 0 }),
  heading: null,
  members: null,
  power: null,
};

/** The fields of the system's sources its structures are drawn from. */
export const STRUCTURE_KEYS = [
  "details",
  "roll",
  "megastructureTypes",
  "starbaseLevels",
  "ambientObjectTypes",
  "names",
  "countries",
  "resourceIcons",
  "templateName",
  "scales",
  "shipSizes",
  "mapColors",
  "ownership",
] as const;

/** What the scene places its structures from. */
export interface StructureScene {
  readonly src: Pick<SystemSources, (typeof STRUCTURE_KEYS)[number]>;
  readonly bodyById: ReadonlyMap<number, SceneBody>;
  /** The source's own layout, before any preview moves its bodies. */
  readonly base: SystemLayout;
  readonly editing: SceneEditing;
  /** Where a drag or an edit it sent holds a megastructure, by its id. */
  readonly moved: LayoutOverride["megastructures"];
  /** Where a drag or an edit it sent holds an ambient object, by its id. */
  readonly movedObjects?: LayoutOverride["ambientObjects"];
  /** Where a drag or an edit it sent holds a fleet, by its id. */
  readonly movedFleets?: LayoutOverride["fleets"];
}

/** What a kind with nothing to draw gives. */
export const NOTHING: never[] = [];

export const NO_STRUCTURE_CHANCE: StructureChance = Object.freeze({
  mayNotSpawn: false,
  random: false,
});

export function structureChance(spawn: StructureSpawn | undefined): StructureChance {
  if (spawn === undefined) return NO_STRUCTURE_CHANCE;
  return { mayNotSpawn: !spawn.always, random: spawn.place.kind === "random" };
}

const keptArt = new WeakMap<object, StructureArt>();
const keptPlate = new WeakMap<object, StructurePlate>();

function sameArt(a: StructureArt, b: StructureArt): boolean {
  return (
    a.modelKey === b.modelKey &&
    a.iconPx === b.iconPx &&
    a.swatch === b.swatch &&
    a.chance.mayNotSpawn === b.chance.mayNotSpawn &&
    a.chance.random === b.chance.random &&
    a.iconKeys.length === b.iconKeys.length &&
    a.iconKeys.every((key, i) => key === b.iconKeys[i])
  );
}

function samePlate(a: StructurePlate, b: StructurePlate): boolean {
  return a.name === b.name && a.named === b.named && a.on === b.on && a.resources === b.resources;
}

/** `fresh`, or the object kept for `row` while it holds what `fresh` does. */
function stable<T extends object>(
  kept: WeakMap<object, T>,
  row: object,
  fresh: T,
  same: (a: T, b: T) => boolean,
): T {
  const last = kept.get(row);
  if (last && same(last, fresh)) return last;
  kept.set(row, fresh);
  return fresh;
}

/** `fresh`, or the art last given for `row` while it draws the same. */
export function artOf(row: object, fresh: StructureArt): StructureArt {
  return stable(keptArt, row, fresh, sameArt);
}

/** `fresh`, or the plate last given for `row` while it shows the same. */
export function plateOf(row: object, fresh: StructurePlate): StructurePlate {
  return stable(keptPlate, row, fresh, samePlate);
}

/** Where a structure stands: about `body` where it has one, else at `at`. */
interface Standing {
  readonly body: SceneBody | undefined;
  readonly at: readonly [number, number] | null;
  readonly offset: readonly [number, number];
  /** The planet whose size it grows with; none for a structure that keeps its own size. */
  readonly sizeBody: SceneBody | undefined;
}

/** Where a structure of `look` stands and how large it is drawn; null for one with no point. */
export function placeStructure(
  look: Exclude<StructureLook, { kind: "none" }>,
  { body, at, offset, sizeBody }: Standing,
  bodyScale: number,
): Pick<SceneStructure, "x" | "y" | "scale"> | null {
  const point = body ? [body.placement.x, body.placement.y] : at;
  if (point == null) return null;
  const scale = look.kind === "model" ? look.scale : 1;
  return {
    x: point[0] + offset[0],
    y: point[1] + offset[1],
    scale: sizeBody ? scale * planetScale(sizeBody.placement.disc, bodyScale) : scale,
  };
}

/** `point`, moved by as much as its body was moved from `was` to `now`, as a preview moves it. */
export function drifted(
  point: readonly [number, number] | null,
  now: BodyPlacement,
  was: BodyPlacement | undefined,
): readonly [number, number] | null {
  if (point === null || was === undefined) return point;
  return [point[0] + now.x - was.x, point[1] + now.y - was.y];
}

/** How a thing at a point of its own is dragged. */
export const FREE: MegastructureMove = Object.freeze({ place: "free" });

/** What the scene does with one kind of structure. */
export interface StructureKindRow {
  /** Those of the system, drawn from its sources. */
  build(scene: StructureScene): SceneStructure[];
  /** What the pointer resting on `shown` says; null for nothing. */
  tip(shown: SceneStructure, ctx: SystemContext): Tip | null;
  /** Opens the Inspector page a click asks for, named `label`. */
  open(ctx: SystemContext, system: number, id: number, label: string): void;
  /**
   * What the open document must support for the page of structure `id`, as the scene `ctx` shows
   * it; null where the structure has no page.
   */
  pageNeeds(ctx: SystemContext, id: number): CapabilityFlag | undefined | null;
  /** The menu a right-click opens; null for the system space's. */
  menu(system: number, id: number): ContextTarget | null;
  /**
   * The drag a press starts, from the scene `frame`, null where that one may not move; no function
   * for a kind that never does.
   */
  readonly drag: ((frame: SystemContext, id: number, from: Pt) => Drag | null) | null;
  /** Its plate's resource icons show tooltips. */
  readonly plateTips: boolean;
}

/** Opens the page `entry` makes. */
export function opensPage(
  entry: (system: number, id: number, label: string) => Entry,
): StructureKindRow["open"] {
  return (_ctx, system, id, label) =>
    useInspectorStore.getState().openFromMap(entry(system, id, label));
}

/** The structure `id` of `kind` that `ctx` shows. */
export function structureIn(
  ctx: Pick<SystemContext, "structures">,
  kind: StructureKind,
  id: number,
): SceneStructure | undefined {
  return ctx.structures.find((s) => s.kind === kind && s.id === id);
}

/** What a megastructure's or a fleet's tooltip says of moving it: how, or why it stays; null where it says nothing. */
function moveHint(move: MegastructureMove | null): string | null {
  switch (move?.place) {
    case undefined:
      return null;
    case "free":
      return t(DRAG_HINTS.movableMegastructure);
    case "body":
      return t(move.floats ? DRAG_HINTS.movableFloating : DRAG_HINTS.movableToBody);
    case "fixed":
      return move.why;
  }
}

/** `lines` under the name of `shown`, and how it moves or why it stays. */
export function movingTip(shown: SceneStructure, lines: Tip["lines"]): Tip {
  const hint = moveHint(shown.move);
  return { title: shown.name, lines: hint === null ? lines : [...lines, hint] };
}

/** The tooltip of a structure that is no fleet: its name, its level where it has one, and how it moves. */
export function placedTip(shown: SceneStructure): Tip {
  return movingTip(
    shown,
    shown.level === null ? [] : [{ label: t("map.system.level"), value: shown.level }],
  );
}
