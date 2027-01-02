import { Container, Graphics } from "pixi.js";
import { ACCENT_COLOR, CAUTION_COLOR, GHOST_ALPHA, REFUSED_COLOR } from "../../../lib/visual/style";
import type { Camera } from "../../Camera";
import { dashedCircle } from "../../layers/dashes";
import { EMPTY_SYSTEM_CONTEXT, type SystemContext } from "../context";
import { sameHandle, type DragMarks } from "../drag";
import {
  DISC_ONLY,
  drawnDisc,
  drawnWormhole,
  exitTriangle,
  onBodyModels,
  ringDashes,
  ringRound,
  SELECTED_GAP_PX,
  SELECTED_WIDTH_PX,
  drawnPoint,
} from "../geometry";
import { handleOf, idOf, sameTarget } from "../picking";
import { HANDLE_RADIUS_PX } from "./HandlesLayer";
import { HOVER_GROW as WORMHOLE_HOVER_GROW } from "./WormholesLayer";
import {
  NO_HIGHLIGHT,
  type PasteGhost,
  type PlaceMark,
  type SceneHighlight,
  type SystemLayer,
} from "./SystemLayer";
import { WalkMarks } from "./walkMarks";

const HOVER_COLOR = 0xffffff;
const HOVER_ALPHA = 0.75;
/** Past the drawn disc, and the stroke width, in screen pixels. */
const HOVER_GAP_PX = 4;
const RING_WIDTH_PX = 1.5;
/** How much bigger the highlighted lane's arrow is drawn, in screen pixels. */
const LANE_GROW_PX = 3;
/**
 * A drag's marks: the ring the body lands on, dashed on its own ring and solid on one it shares or
 * overlaps; the soft ring round the body it shares with; the ring round a host or a body that
 * refuses it; and a hovered or dragged handle, grown past the drawn one. Widths in screen pixels.
 */
const TARGET_WIDTH_PX = 1.5;
const OWN_RING_ALPHA = 0.8;
const SOFT_ALPHA = 0.5;
const HANDLE_GROW_PX = 2;
/** A moon that comes along with its selected planet: a fainter, tighter ring than the selection. */
const COMES_ALONG_ALPHA = 0.45;
/** A cut body and its moons: a dashed outline where the selection ring would stand. */
const CUT_COLOR = 0xffffff;
const CUT_ALPHA = 0.75;
const CUT_DASHES = 12;
/** Where a lone cut planet would be pasted: its orbit dashed, its disc faint as a drag ghost. */
const PASTE_RING_ALPHA = 0.85;
/** The cross at the pointer where a click would put something: its ring, and how far its arms reach. */
const CROSS_RING_PX = 7;
const CROSS_ARM_PX = 14;

/**
 * The hover ring, the selection rings and the highlighted lane's arrow, and the selected body's
 * walk marks. The moons of a planet selected to move have a fainter ring, and cut bodies a dashed
 * outline. A lone cut planet's paste shows as a ghost, and a cross or a belt's dashed circle where a
 * click would put what waits for one. A change of highlight draws again only the
 * marks it touches.
 */
export class HighlightLayer implements SystemLayer {
  readonly container = new Container();
  private readonly g = new Graphics();
  readonly walk = new WalkMarks(this.container);
  readonly dragMarks = new Graphics();
  readonly cutRings = new Graphics();
  readonly pasteGhost = new Graphics();
  readonly placeMark = new Graphics();
  readonly wormholeRing = new Graphics();
  private ctx: SystemContext = EMPTY_SYSTEM_CONTEXT;
  private ref: SceneHighlight = NO_HIGHLIGHT;
  /** The cut bodies and the moons that go with them, as last outlined. */
  private cut: ReadonlySet<number> = new Set();
  private cam: Camera | null = null;
  private drawnRev = -1;
  private readonly unsubModels = onBodyModels(
    () => this.ctx.bodies,
    () => this.redraw(null),
  );

  constructor() {
    this.dragMarks.label = "drag";
    this.cutRings.label = "cut";
    this.pasteGhost.label = "paste-ghost";
    this.placeMark.label = "place-mark";
    this.wormholeRing.label = "wormhole-ring";
    this.container.addChild(
      this.pasteGhost,
      this.dragMarks,
      this.cutRings,
      ...this.walk.parts,
      this.wormholeRing,
      this.g,
      this.placeMark,
    );
  }

  rebuild(ctx: SystemContext): void {
    this.ctx = ctx;
    this.redraw(null);
  }

  setHighlighted(ref: SceneHighlight): void {
    const was = this.ref;
    this.ref = ref;
    this.redraw(was);
  }

  onViewport(cam: Camera): void {
    this.cam = cam;
    if (cam.rev === this.drawnRev) return;
    this.redraw(null);
  }

  /** Draws everything again, or, after a change of highlight from `was`, what it touches. */
  private redraw(was: SceneHighlight | null): void {
    const cam = this.cam;
    if (!cam) return;
    const ref = this.ref;
    const before = was ?? ref;
    const all = was === null || cam.rev !== this.drawnRev;
    this.drawnRev = cam.rev;
    const changed = (...keys: Array<keyof SceneHighlight>) =>
      all || keys.some((key) => before[key] !== ref[key]);
    const hoverMoved = all || !sameTarget(before.hover, ref.hover);
    if (changed("selectedBody", "linkedBody")) {
      this.walk.draw(this.ctx, cam, ref.selectedBody, ref.linkedBody);
    }
    if (all || !sameHandle(handleOf(before.hover), handleOf(ref.hover))) {
      this.drawDrag(cam, this.ctx.drag);
    }
    if (changed("pasteGhost")) this.drawPasteGhost(cam, ref.pasteGhost);
    if (changed("placeMark")) this.drawPlaceMark(cam, ref.placeMark);
    const cutMoved = changed("cutBodies");
    if (cutMoved) this.drawCut(cam);
    if (
      hoverMoved ||
      cutMoved ||
      changed("selectedBody", "selectedBodies", "selectedFleets", "lane")
    ) {
      this.drawRings(cam);
    }
    if (hoverMoved || changed("selectedWormhole")) this.ringWormhole(cam);
  }

  /**
   * The hover ring, the selection rings and those of the moons that come along, none on a cut
   * body, and the highlighted lane's arrow and the hovered one.
   */
  private drawRings(cam: Camera): void {
    const g = this.g.clear();
    const px = 1 / cam.scale;
    const cut = this.cut;
    const ring = (id: number | null, gap: number, width: number, color: number, alpha: number) => {
      const body = id === null ? undefined : this.ctx.bodyById.get(id);
      if (!body) return;
      ringRound(g, body, cam, gap);
      g.stroke({ color, alpha, width: width * px });
    };
    ring(idOf(this.ref.hover, "body"), HOVER_GAP_PX, RING_WIDTH_PX, HOVER_COLOR, HOVER_ALPHA);
    const selectedIds = new Set(this.ref.selectedBodies);
    if (this.ref.selectedBody !== null) selectedIds.add(this.ref.selectedBody);
    for (const selectedId of selectedIds) {
      if (!cut.has(selectedId)) {
        ring(selectedId, SELECTED_GAP_PX, SELECTED_WIDTH_PX, ACCENT_COLOR, 1);
      }
    }
    for (const moon of this.movingMoons(this.ref.selectedBodies)) {
      if (!selectedIds.has(moon) && !cut.has(moon)) {
        ring(moon, HOVER_GAP_PX, RING_WIDTH_PX, ACCENT_COLOR, COMES_ALONG_ALPHA);
      }
    }
    for (const fleet of this.ctx.structures) {
      if (fleet.kind !== "fleet" || !this.ref.selectedFleets.includes(fleet.id)) continue;
      const { x, y } = drawnPoint(fleet, cam.scale);
      g.circle(x, y, (fleet.iconPx / 2 + SELECTED_GAP_PX) * px);
      g.stroke({ color: ACCENT_COLOR, alpha: 1, width: SELECTED_WIDTH_PX * px });
    }
    const hoverExit = idOf(this.ref.hover, "exit");
    for (const exit of this.ctx.exits) {
      if (exit.neighbour === this.ref.lane) {
        g.poly(exitTriangle(exit, cam.scale, LANE_GROW_PX)).fill({ color: ACCENT_COLOR });
      } else if (exit.neighbour === hoverExit) {
        g.poly(exitTriangle(exit, cam.scale, 1)).stroke({
          color: HOVER_COLOR,
          alpha: HOVER_ALPHA,
          width: RING_WIDTH_PX * px,
        });
      }
    }
  }

  /**
   * What a drag marks: a faint disc where the body stood, the ring it lands on, the body it shares
   * that ring with or stands on, a host or a refusing body ringed, each body a dragged megastructure
   * may be dropped on ringed faintly, and the handle held or hovered.
   */
  private drawDrag(cam: Camera, drag: DragMarks | null): void {
    const g = this.dragMarks.clear();
    const px = 1 / cam.scale;
    const scene = (id: number | null) => (id === null ? undefined : this.ctx.bodyById.get(id));
    const placed = (id: number | null) => scene(id)?.placement;
    const around = (id: number | null, color: number, alpha: number) => {
      const found = scene(id);
      if (!found) return;
      ringRound(g, found, cam, SELECTED_GAP_PX);
      g.stroke({ color, alpha, width: TARGET_WIDTH_PX * px });
    };
    if (drag?.ghost) {
      const { x, y, disc } = drag.ghost;
      g.circle(x, y, drawnDisc(disc, cam.scale, scene(drag.body)?.look ?? DISC_ONLY)).fill({
        color: HOVER_COLOR,
        alpha: GHOST_ALPHA / 2,
      });
    }
    const ring = placed(drag?.body ?? null)?.ring;
    if (drag && ring) {
      const width = TARGET_WIDTH_PX * px;
      if (drag.tone === "shared" || drag.tone === "overlap") {
        const color = drag.tone === "overlap" ? CAUTION_COLOR : ACCENT_COLOR;
        g.circle(ring.cx, ring.cy, ring.radius).stroke({ color, width });
      } else {
        dashedCircle(g, ring.cx, ring.cy, ring.radius, ringDashes(ring.radius, cam.scale));
        g.stroke({ color: ACCENT_COLOR, alpha: OWN_RING_ALPHA, width });
      }
    }
    for (const target of drag?.targets ?? []) {
      if (target !== drag?.host) around(target, ACCENT_COLOR, SOFT_ALPHA);
    }
    if (drag?.tone === "shared") around(drag.other, ACCENT_COLOR, SOFT_ALPHA);
    if (drag?.tone === "overlap") around(drag.other, CAUTION_COLOR, 1);
    if (drag?.tone === "refused") around(drag.other, REFUSED_COLOR, 1);
    around(drag?.host ?? null, ACCENT_COLOR, 1);
    const held = drag?.handle ?? handleOf(this.ref.hover);
    const handles = held ? this.ctx.handles.filter((h) => sameHandle(h.ref, held)) : [];
    for (const handle of handles) {
      g.circle(handle.x, handle.y, (HANDLE_RADIUS_PX + HANDLE_GROW_PX) * px)
        .fill({ color: ACCENT_COLOR, alpha: SOFT_ALPHA })
        .stroke({ color: ACCENT_COLOR, width: TARGET_WIDTH_PX * px });
    }
  }

  /** The selected wormhole's ring, just past its swirl as drawn, grown with it under the pointer. */
  private ringWormhole(cam: Camera): void {
    const g = this.wormholeRing.clear();
    const id = this.ref.selectedWormhole;
    const hole = id === null ? undefined : this.ctx.wormholes.find((w) => w.id === id);
    if (!hole) return;
    const px = 1 / cam.scale;
    const grow = id === idOf(this.ref.hover, "wormhole") ? WORMHOLE_HOVER_GROW : 1;
    const r = drawnWormhole(cam.scale) * grow + SELECTED_GAP_PX * px;
    g.circle(hole.x, hole.y, r).stroke({
      color: ACCENT_COLOR,
      alpha: 1,
      width: SELECTED_WIDTH_PX * px,
    });
  }

  /** The moons of `planets` that are not among them, which move with their planet. */
  private movingMoons(planets: readonly number[]): number[] {
    if (planets.length === 0) return [];
    const moving = new Set(planets);
    return this.ctx.bodies.flatMap(({ placement: { id, moon, parent } }) =>
      moon && parent !== null && moving.has(parent) && !moving.has(id) ? [id] : [],
    );
  }

  /** A dashed outline round each cut body and each moon that goes with it. */
  private drawCut(cam: Camera): void {
    const g = this.cutRings.clear();
    const cut = new Set([...this.ref.cutBodies, ...this.movingMoons(this.ref.cutBodies)]);
    this.cut = cut;
    const px = 1 / cam.scale;
    for (const id of cut) {
      const found = this.ctx.bodyById.get(id);
      if (found) ringRound(g, found, cam, SELECTED_GAP_PX, CUT_DASHES);
    }
    if (cut.size > 0) g.stroke({ color: CUT_COLOR, alpha: CUT_ALPHA, width: RING_WIDTH_PX * px });
  }

  /** The orbit a lone cut planet would be pasted on, dashed, and its faint disc where it lands. */
  private drawPasteGhost(cam: Camera, ghost: PasteGhost | null): void {
    const g = this.pasteGhost.clear();
    if (!ghost) return;
    const width = TARGET_WIDTH_PX / cam.scale;
    dashedCircle(g, 0, 0, ghost.radius, ringDashes(ghost.radius, cam.scale));
    g.stroke({ color: ACCENT_COLOR, alpha: PASTE_RING_ALPHA, width });
    g.circle(ghost.x, ghost.y, drawnDisc(ghost.disc, cam.scale, DISC_ONLY))
      .fill({ color: HOVER_COLOR, alpha: GHOST_ALPHA / 2 })
      .stroke({ color: ACCENT_COLOR, alpha: PASTE_RING_ALPHA, width });
  }

  /** The dashed circle of a belt, or the cross of anything else, that a click would put there. */
  private drawPlaceMark(cam: Camera, mark: PlaceMark | null): void {
    const g = this.placeMark.clear();
    if (!mark) return;
    const px = 1 / cam.scale;
    if (mark.kind === "belt") {
      dashedCircle(g, 0, 0, mark.radius, ringDashes(mark.radius, cam.scale));
    } else {
      const { x, y } = mark;
      const [ring, arm] = [CROSS_RING_PX * px, CROSS_ARM_PX * px];
      g.circle(x, y, ring);
      for (const [dx, dy] of [
        [1, 0],
        [-1, 0],
        [0, 1],
        [0, -1],
      ]) {
        g.moveTo(x + dx * ring, y + dy * ring).lineTo(x + dx * arm, y + dy * arm);
      }
    }
    g.stroke({ color: ACCENT_COLOR, width: TARGET_WIDTH_PX * px });
  }

  destroy(): void {
    this.unsubModels();
    this.container.destroy({ children: true });
  }
}
