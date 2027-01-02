import type { LaneRef, SelectionMode } from "../../store/editorStore";
import type { BrushTool } from "../../lib/brush/brushTools";
import type { Pt } from "../../lib/geometry/pt";
import type { ShapeDragMods, ShapeHandleId, ShapePick } from "../../lib/shapes/types";
import type { ContextTarget } from "../../store/mapChromeStore";
import type { FeZonePick, NebulaPick, RotatePick } from "../picking";
import type { MapEdge } from "../picking/edges";
import type { Zone } from "../picking/zones";

export type InputKind = "down" | "move" | "up" | "cancel";

/** Where a lane drag starts: a star's port (or the group it is selected with), or a zone's port. */
export type LaneSource = { kind: "systems"; ids: number[] } | { kind: "feZone"; anchor: number };

/**
 * What a lane drag would snap to: a system, or a zone's ring; `valid` is false when nothing
 * dragged could be joined to it, being already linked to it or its own anchor.
 */
export type LaneTarget =
  | { kind: "system"; id: number; valid: boolean }
  | { kind: "feZone"; anchor: number; valid: boolean };

/**
 * What a drag in the Shape tool does: draw a new shape from the press point `anchor`, move the
 * pending shape from the press point `press`, drag one of its handles, or with Alt draw a shape
 * from `anchor` and erase the systems inside it.
 */
export type ShapeDrag =
  | { kind: "draw"; anchor: Pt }
  | { kind: "erase"; anchor: Pt }
  | { kind: "move"; press: Pt }
  | { kind: "handle"; id: ShapeHandleId };

/** One pointer event resolved against the map: screen and world position plus the pick. */
export interface MapInput {
  kind: InputKind;
  sx: number;
  sy: number;
  wx: number;
  wy: number;
  /** 0 left, 2 right; -1 on a move. */
  button: number;
  shift: boolean;
  /** Ctrl, or Cmd on a Mac. */
  ctrl: boolean;
  alt: boolean;
  /** The event's `timeStamp` in milliseconds, which double-clicks are counted from. */
  time: number;
  /** The store's selection, so a drag from a selected star can act on the whole group. */
  selection: number[];
  system: number | null;
  /** Where on `system`, or on `feZone`'s ring, the pointer is; null when neither is under it. */
  zone: Zone | null;
  /** The nearest lane or zone link within tolerance, looked up only when no system is under the pointer. */
  edge: MapEdge | null;
  /** The pointer is on the hovered edge's midpoint "×". */
  midpointHit: boolean;
  /** What a lane drag from the pressed port would snap to; null when nothing is pressed. */
  snap: LaneTarget | null;
  /** A fallen empire zone's ring under the pointer, looked up only when no system and no edge is. */
  feZone: FeZonePick | null;
  /** The nebula part under the pointer, looked up only when no system, edge or ring is. */
  nebula: NebulaPick | null;
  /** The pending shape's handle, or its inside, under the pointer; looked up only in the Shape tool. */
  shape: ShapePick | null;
  /** A multi-selection's pivot or rotate handle under the pointer, looked up only in the Select tool. */
  rotate: RotatePick | null;
  /**
   * A prevented pair's dash under the pointer, looked up only for a right-click on no system and
   * no edge, so nothing else a pointer does ever meets it.
   */
  prevented: LaneRef | null;
  /** The country whose territory shows under a right-click on nothing else; null for none. */
  territory: number | null;
}

/** What the Select tool asks of the map. Edits become ops; previews stay on the map. */
export interface SelectIntent {
  select(id: number): void;
  toggleSelect(id: number): void;
  selectLane(lane: LaneRef): void;
  clearSelection(): void;
  /** Shows system `id` on its own, where the open document offers that. */
  enterSystem(id: number): void;
  /** The marquee's corners in world units, in press order. */
  previewMarquee(x0: number, y0: number, x1: number, y1: number): void;
  /** Drops the marquee rectangle, whether or not it selected anything. */
  endMarquee(): void;
  /** Selects every system inside the world rectangle, `x0 <= x1` and `y0 <= y1`. */
  selectInRect(wx0: number, wy0: number, wx1: number, wy1: number, mode: SelectionMode): void;
  previewMove(id: number, x: number, y: number): void;
  commitMove(id: number, x: number, y: number): void;
  /** Rigid move of `ids` by a world offset from the press point. */
  previewMoveGroup(ids: number[], dx: number, dy: number): void;
  commitMoveGroup(ids: number[], dx: number, dy: number): void;
  cancelMove(): void;
  /** Rubber lines from `from` (every system of a group) to the same point or target. */
  previewLane(from: LaneSource, x: number, y: number, target: LaneTarget | null): void;
  /** Drops the rubber line, whether or not the lane was connected. */
  endLane(): void;
  /** Adds the lanes, or the zone links, from `from` to `target` that are not there yet. */
  connect(from: LaneSource, target: LaneTarget): void;
  /** Removes the lane, or unlinks the system from the zone. */
  cut(edge: MapEdge): void;
  selectNebula(index: number): void;
  /** The nebula's centre follows the pointer; the controller keeps the grab offset. */
  previewNebula(index: number, x: number, y: number): void;
  commitNebula(index: number, x: number, y: number): void;
  /** The pointer's world point, which the controller reads as a radius about the fixed centre. */
  previewNebulaRadius(index: number, x: number, y: number): void;
  commitNebulaRadius(index: number, x: number, y: number): void;
  /** Drops the ghost ring, whether or not the drag changed anything. */
  endNebula(): void;
  /** A click on a zone's ring selects the system that anchors it. */
  selectFeZone(anchor: number): void;
  /** The ring follows the pointer, snapped to the mod's grid around the same anchor. */
  previewFeZone(anchor: number, x: number, y: number): void;
  commitFeZone(anchor: number, x: number, y: number): void;
  /** Drops the previewed ring, whether or not the drag changed anything. */
  endFeZone(): void;
  /** The selection turned `degrees` about its pivot, clockwise as the map shows it. */
  previewRotate(degrees: number): void;
  /** Sends the turn as one edit. */
  commitRotate(degrees: number): void;
  /** Drops the turn's preview and sends nothing. */
  cancelRotate(): void;
  /** The pivot follows the pointer to the world point (x, y). */
  previewPivot(x: number, y: number): void;
  commitPivot(x: number, y: number): void;
  /** Puts back the pivot the drag started from. */
  cancelPivot(): void;
  contextMenu(target: ContextTarget, sx: number, sy: number): void;
}

/** What a brush asks of the map. */
export interface BrushIntent {
  /**
   * The brush circle follows the pointer, drawn for the tool a press there would use; `flipped`
   * while Alt flips a brush that has no inverse.
   */
  hoverBrush(tool: BrushTool, x: number, y: number, flipped: boolean): void;
  /** A stroke of `tool` starts at the pointer, `flipped` as `hoverBrush` has it. */
  beginStroke(tool: BrushTool, x: number, y: number, flipped: boolean): void;
  /** The stroke reaches on to the pointer. */
  extendStroke(x: number, y: number): void;
  /** Sends the stroke as one edit. */
  commitStroke(): void;
  /** Drops the stroke in progress and sends nothing. */
  cancelStroke(): void;
  /** Hides the brush circle. */
  endBrush(): void;
}

/** What the Shape tool asks of the map. */
export interface ShapeIntent {
  /** The drag reaches the world point (x, y); the pending shape follows, snapped as `mods` say. */
  shapeDrag(drag: ShapeDrag, x: number, y: number, mods: ShapeDragMods): void;
  /** The drag is over; `cancelled` puts back the shape it started from. */
  endShapeDrag(cancelled: boolean): void;
}

/** What the Territory tool asks of the map. */
export interface TerritoryIntent {
  /** Marks a system for the Territory tool's empire, or takes that mark off. */
  markSystem(id: number): void;
  /** A marking stroke starts at, or reaches on to, the world point (x, y). */
  sweepMarks(x: number, y: number): void;
  /** The marking stroke is over; `cancelled` puts back the marks from before it. */
  endMarks(cancelled: boolean): void;
  /** Says who has `system` and who it is marked for, beside the pointer; null says nothing. */
  hoverMark(system: number | null, sx: number, sy: number): void;
}

/** What the tools ask of the map between them; each is built with its own part. */
export type MapIntent = SelectIntent & BrushIntent & ShapeIntent & TerritoryIntent;

/** A tool's control model, which turns inputs into the intents it was built with. */
export interface MapModel {
  handle(input: MapInput): void;
  cursor(): string;
  /** True while a press or a drag is in progress. */
  busy(): boolean;
  /** Whether the press has become a drag or a stroke. */
  dragging(): boolean;
  /** Drops any half-finished action and clears its preview. */
  reset(): void;
  /**
   * The pointer has left the map or pans it, with no press in progress: takes down what follows
   * it, for a tool that shows anything there.
   */
  leave?(): void;
}
