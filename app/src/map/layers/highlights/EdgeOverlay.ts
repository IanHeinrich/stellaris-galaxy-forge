import { Graphics } from "pixi.js";
import { ACCENT_COLOR, HANDLE_COLOR } from "../../../lib/visual/style";
import type { LaneRef } from "../../../store/editorStore";
import type { DrawnPositions } from "../../drawnPositions";
import { edgeEnds, sameEdge, sameLane, type MapEdge } from "../../picking/edges";
import { MIDPOINT_HIT_PX } from "../../picking/zones";
import type { Systems } from "../../RenderContext";
import { placeAt } from "./placeAt";

const HOVER_LANE = { color: 0xffffff, alpha: 0.5, widthPx: 3 };
const SELECTED_LANE = { color: ACCENT_COLOR, alpha: 0.9, widthPx: 4 };
const MIDPOINT = { fill: HANDLE_COLOR, stroke: 0xffffff, arm: 3.5 };

function midpointButton(): Graphics {
  const g = new Graphics({ label: "midpoint" });
  const a = MIDPOINT.arm;
  g.circle(0, 0, MIDPOINT_HIT_PX).fill({ color: MIDPOINT.fill, alpha: 0.85 });
  g.circle(0, 0, MIDPOINT_HIT_PX).stroke({ color: MIDPOINT.stroke, width: 1, alpha: 0.6 });
  g.moveTo(-a, -a).lineTo(a, a).moveTo(a, -a).lineTo(-a, a);
  g.stroke({ color: MIDPOINT.stroke, width: 1.5, alpha: 0.9 });
  g.visible = false;
  return g;
}

/** The selected lane, and the hovered edge (a lane or a zone's link) with its "×". */
export class EdgeOverlay {
  readonly lines = new Graphics({ label: "laneLines" });
  readonly midpoint = midpointButton();
  private hovered: MapEdge | null = null;
  private selected: LaneRef | null = null;
  private camScale = 1;

  constructor(private readonly drawn: DrawnPositions) {}

  setHovered(edge: MapEdge | null, systems: Systems): void {
    if (sameEdge(this.hovered, edge)) return;
    this.hovered = edge;
    this.draw(systems);
  }

  setSelected(lane: LaneRef | null, systems: Systems): void {
    if (sameLane(this.selected, lane)) return;
    this.selected = lane;
    this.draw(systems);
  }

  onScale(camScale: number, systems: Systems): void {
    this.camScale = camScale;
    this.draw(systems);
  }

  draw(systems: Systems): void {
    this.lines.clear();
    const { hovered, selected } = this;
    this.stroke(selected && { kind: "lane", lane: selected }, SELECTED_LANE, systems);
    const isSelected = hovered?.kind === "lane" && sameLane(hovered.lane, selected);
    if (!isSelected) this.stroke(hovered, HOVER_LANE, systems);
    const ends = edgeEnds(systems, hovered, this.drawn.at);
    placeAt(this.midpoint, ends && { x: (ends.a.x + ends.b.x) / 2, y: (ends.a.y + ends.b.y) / 2 });
  }

  private stroke(edge: MapEdge | null, style: typeof HOVER_LANE, systems: Systems): void {
    const ends = edgeEnds(systems, edge, this.drawn.at);
    if (!ends) return;
    this.lines
      .moveTo(ends.a.x, ends.a.y)
      .lineTo(ends.b.x, ends.b.y)
      .stroke({ color: style.color, alpha: style.alpha, width: style.widthPx / this.camScale });
  }
}
