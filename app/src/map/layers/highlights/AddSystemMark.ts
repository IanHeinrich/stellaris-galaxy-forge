import { Container, Graphics } from "pixi.js";
import type { Pt } from "../../../lib/geometry/pt";
import { ALLOWED_COLOR, REFUSED_COLOR } from "../../../lib/visual/style";
import type { AddSystemPreview } from "../../../store/mapChromeStore";
import { PICK_RADIUS_PX } from "../../picking/zones";
import { dashedCircle } from "../dashes";
import { placeAt } from "./placeAt";

const CLEAR = { color: ALLOWED_COLOR, alpha: 0.9 };
const REFUSED = { color: REFUSED_COLOR, alpha: 0.9 };
const MARKER_DASHES = 12;
const MARKER_WIDTH = 1.5;
const EDGE_DASHES = 160;

/**
 * Where a system is being added: a mark the size of a star's click area on screen, and how far
 * out a system may stand when the point is past it.
 */
export class AddSystemMark {
  readonly container = new Container({ label: "addSystem" });
  private readonly marker = new Graphics({ label: "addSystemMarker" });
  private readonly edge = new Graphics({ label: "addSystemEdge" });

  constructor() {
    this.container.addChild(this.edge, this.marker);
  }

  set(preview: AddSystemPreview | null): void {
    this.marker.clear();
    this.edge.clear();
    placeAt(this.marker, preview);
    if (!preview) return;
    const refused = preview.tooClose || preview.edge !== null;
    dashedCircle(this.marker, 0, 0, PICK_RADIUS_PX, MARKER_DASHES);
    this.marker.stroke({ ...(refused ? REFUSED : CLEAR), width: MARKER_WIDTH });
    if (preview.edge !== null) {
      dashedCircle(this.edge, 0, 0, preview.edge, EDGE_DASHES);
      this.edge.stroke({ ...REFUSED, pixelLine: true });
    }
  }

  setPixelScale(scale: Pt): void {
    this.marker.scale.set(scale.x, scale.y);
  }
}
