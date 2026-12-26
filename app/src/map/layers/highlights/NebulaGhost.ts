import { Graphics } from "pixi.js";
import { NEBULA_COLOR } from "../../../lib/visual/style";
import type { NebulaPreview } from "../../nebulaPreview";
import { dashedCircle } from "../dashes";

const RING = { color: NEBULA_COLOR, alpha: 0.9 };
const RING_DASHES = 48;

/** The dashed ring a nebula drag proposes, until the pointer comes up. */
export class NebulaGhost {
  readonly graphics = new Graphics({ label: "nebulaGhost" });

  set(preview: NebulaPreview | null): void {
    const g = this.graphics;
    g.clear();
    if (!preview || preview.radius <= 0) return;
    dashedCircle(g, preview.x, preview.y, preview.radius, RING_DASHES);
    g.stroke({ ...RING, pixelLine: true });
  }
}
