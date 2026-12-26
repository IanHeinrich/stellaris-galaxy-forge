import type { Pt } from "../../lib/geometry/pt";
import { applySymmetric } from "../../store/editor/editorEdits";
import { linkToFeZoneAll, unlinkFromFeZone } from "../../store/editor/feZoneEdits";
import { connectSelectedTo } from "../../store/editor/laneEdits";
import { useEditorStore, type LaneRef, type SelectionMode } from "../../store/editorStore";
import { useGalaxyStore } from "../../store/galaxyStore";
import { useInspectorStore } from "../../store/inspectorStore";
import { useMapChromeStore, type ContextTarget } from "../../store/mapChromeStore";
import { canEnterSystem, useSceneStore } from "../../store/sceneStore";
import type { Camera } from "../Camera";
import type { DrawnPositions } from "../drawnPositions";
import type { HighlightsLayer } from "../layers/HighlightsLayer";
import type { MapLayer } from "../layers/MapLayer";
import type { MapEdge } from "../picking/edges";
import { FeZoneDrag } from "./feZoneDrag";
import type { GestureReporter } from "./gesture";
import type { LaneSource, LaneTarget, MapInput, SelectIntent } from "./MapIntent";
import { MoveDrag } from "./moveDrag";
import { NebulaDrag } from "./nebulaDrag";
import { PivotDrag } from "./pivotDrag";
import { gizmoOf, groupOf } from "./press";

const editor = () => useEditorStore.getState();

/** The inspector section a click on a ring opens; the section's own id. */
const FE_ZONE_SECTION = "system.feZone";

/** Opens a section the user has folded, leaving one that is open alone. */
function expandSection(id: string): void {
  const inspector = useInspectorStore.getState();
  if (inspector.collapsed(id, false)) inspector.toggleSection(id, false);
}

/**
 * What the Select tool asks of the map: selections, menus and cuts go to the stores, and each
 * drag to the class that previews it and sends its edit.
 */
export class SelectEdits implements SelectIntent {
  private readonly nebulae: NebulaDrag;
  private readonly feZones: FeZoneDrag;
  private readonly moves: MoveDrag;
  private readonly pivot = new PivotDrag();
  /** What a lane drag would start from once the button is down; the snap skips it. */
  private from: LaneSource | null = null;
  /** Offset from the pointer to the pressed system's or nebula's centre, so a move keeps the grab point. */
  private grab: Pt = { x: 0, y: 0 };

  /** `unhover` lets go of what the pointer rests on, before a menu opens or a lane goes. */
  constructor(
    private readonly cam: Camera,
    private readonly highlights: HighlightsLayer,
    layers: readonly MapLayer[],
    private readonly drawn: DrawnPositions,
    private readonly gesture: GestureReporter,
    private readonly unhover: () => void,
  ) {
    this.nebulae = new NebulaDrag(cam, highlights);
    this.feZones = new FeZoneDrag(cam, highlights);
    this.moves = new MoveDrag(layers, drawn);
  }

  get laneFrom(): LaneSource | null {
    return this.from;
  }

  /** Takes down what a lane drag would start from, and where on the system or nebula the press grabbed it. */
  pressed(input: MapInput): void {
    const { systems, nebulae } = useGalaxyStore.getState();
    const system = input.system === null || gizmoOf(input) ? undefined : systems.get(input.system);
    this.from = system
      ? { kind: "systems", ids: groupOf(input.selection, system.id) ?? [system.id] }
      : input.feZone
        ? { kind: "feZone", anchor: input.feZone.anchor }
        : null;
    const grabbed =
      system ?? (input.nebula?.part === "ring" ? nebulae[input.nebula.index] : undefined);
    this.grab = grabbed ? { x: grabbed.x - input.wx, y: grabbed.y - input.wy } : { x: 0, y: 0 };
  }

  released(): void {
    this.from = null;
  }

  select(id: number): void {
    void editor().select(id);
  }

  toggleSelect(id: number): void {
    void editor().toggleSelect(id);
  }

  selectLane(lane: LaneRef): void {
    editor().selectLane(lane);
  }

  clearSelection(): void {
    void editor().select(null);
    editor().selectLane(null);
  }

  enterSystem(id: number): void {
    if (canEnterSystem()) useSceneStore.getState().enterSystem(id);
  }

  previewMarquee(x0: number, y0: number, x1: number, y1: number): void {
    this.highlights.setMarquee({
      x0: Math.min(x0, x1),
      y0: Math.min(y0, y1),
      x1: Math.max(x0, x1),
      y1: Math.max(y0, y1),
    });
  }

  endMarquee(): void {
    this.highlights.setMarquee(null);
  }

  selectInRect(x0: number, y0: number, x1: number, y1: number, mode: SelectionMode): void {
    const ids: number[] = [];
    for (const s of useGalaxyStore.getState().systems.values()) {
      const y = this.drawn.y(s);
      if (s.x >= x0 && s.x <= x1 && y >= y0 && y <= y1) ids.push(s.id);
    }
    void editor().setSelection(ids, mode);
  }

  previewMove(id: number, x: number, y: number): void {
    this.moves.move(id, x + this.grab.x, y + this.grab.y);
  }

  commitMove(id: number, x: number, y: number): void {
    this.moves.commitMove(id, x + this.grab.x, y + this.grab.y);
  }

  previewMoveGroup(ids: number[], dx: number, dy: number): void {
    this.moves.moveGroup(ids, dx, dy);
  }

  commitMoveGroup(ids: number[], dx: number, dy: number): void {
    this.moves.commitGroup(ids, dx, dy);
  }

  cancelMove(): void {
    this.moves.cancel();
  }

  previewLane(from: LaneSource, x: number, y: number, target: LaneTarget | null): void {
    this.highlights.laneDrag.setRubber({ from, x, y, target });
    this.gesture.connect();
  }

  endLane(): void {
    this.highlights.laneDrag.setRubber(null);
    this.gesture.endConnect();
  }

  connect(from: LaneSource, target: LaneTarget): void {
    if (target.kind === "feZone") {
      if (from.kind === "systems") void linkToFeZoneAll(target.anchor, from.ids);
    } else if (from.kind === "feZone") {
      void linkToFeZoneAll(from.anchor, [target.id]);
    } else if (from.ids.length > 1) {
      void connectSelectedTo(target.id);
    } else {
      void applySymmetric({ type: "AddLane", a: from.ids[0], b: target.id, bridge: false });
    }
  }

  cut(edge: MapEdge): void {
    this.unhover();
    if (edge.kind === "lane") {
      void applySymmetric({ type: "RemoveLane", a: edge.lane.a, b: edge.lane.b });
    } else {
      void unlinkFromFeZone(edge.anchor, edge.system);
    }
  }

  selectNebula(index: number): void {
    editor().selectNebula(index);
  }

  previewNebula(index: number, x: number, y: number): void {
    this.nebulae.move(index, x + this.grab.x, y + this.grab.y, x, y);
  }

  commitNebula(index: number, x: number, y: number): void {
    this.nebulae.commitMove(index, x + this.grab.x, y + this.grab.y);
  }

  previewNebulaRadius(index: number, x: number, y: number): void {
    this.nebulae.resize(index, x, y);
  }

  commitNebulaRadius(index: number, x: number, y: number): void {
    this.nebulae.commitResize(index, x, y);
  }

  endNebula(): void {
    this.nebulae.end();
  }

  selectFeZone(anchor: number): void {
    void editor().select(anchor);
    expandSection(FE_ZONE_SECTION);
  }

  previewFeZone(anchor: number, x: number, y: number): void {
    this.feZones.move(anchor, x, y);
  }

  commitFeZone(anchor: number, x: number, y: number): void {
    this.feZones.commit(anchor, x, y);
  }

  endFeZone(): void {
    this.feZones.end();
  }

  previewRotate(degrees: number): void {
    this.moves.rotate(degrees);
  }

  commitRotate(degrees: number): void {
    this.moves.commitRotate(degrees);
  }

  cancelRotate(): void {
    this.moves.cancel();
  }

  previewPivot(x: number, y: number): void {
    this.pivot.move(x, y);
  }

  commitPivot(x: number, y: number): void {
    this.pivot.commit(x, y);
  }

  cancelPivot(): void {
    this.pivot.cancel();
  }

  contextMenu(target: ContextTarget, x: number, y: number): void {
    this.unhover();
    const at = this.cam.screenToWorld(x, y);
    const one = this.cam.worldToScreen(at.x + 1, at.y + 1);
    const perUnit = { x: one.x - x, y: one.y - y };
    useMapChromeStore.getState().openContextMenu({ target, x, y, at, perUnit });
  }
}
