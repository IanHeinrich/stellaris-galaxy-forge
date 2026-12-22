import { Container, Graphics } from "pixi.js";
import type { BorderDefines } from "../../generated/BorderDefines";
import type { GalaxyDelta } from "../../generated/GalaxyDelta";
import type { Region } from "../../lib/geometry/polygon";
import type { Reply } from "../../lib/geometry/territories";
import { territoryParams } from "../../lib/geometry/territory";
import { InlineTerritoryClient, type TerritoryClient } from "../../lib/geometry/territoryClient";
import { NO_MARKS, type Marks } from "../../lib/territoryMarks";
import { ALLOWED_COLOR, REFUSED_COLOR } from "../../lib/visual/style";
import type { Camera } from "../Camera";
import { EMPTY_CONTEXT, type RenderContext } from "../RenderContext";
import type { MapLayer } from "./MapLayer";
import { groundMoved, groundOf, type Ground } from "./regionGround";
import {
  fillRegion,
  strokeInside,
  strokeUnit,
  stripedFill,
  stripePeriod,
  type Slant,
} from "./regionPainter";

/** What a marked system becomes, which is all its stripes tell. */
type Fate = "given" | "unowned";

/** The key each fate's systems are traced under. */
const FATES: readonly Fate[] = ["given", "unowned"];

const STRIPES: Record<Fate, { color: number; slant: Slant }> = {
  given: { color: ALLOWED_COLOR, slant: "rising" },
  unowned: { color: REFUSED_COLOR, slant: "falling" },
};
/** Light enough to tell the owner's colour under a stripe, strong enough to read over any of them. */
const STRIPE_ALPHA = 0.55;
/**
 * Screen pixels across an area's outline and the dark casing inside it, which sets the outline
 * off from an empire of its own colour.
 */
const LINE_PX = 2.5;
const CASING_PX = 5;
const CASING = { color: 0x000000, alpha: 0.75 };

/**
 * The systems the Territory tool has marked, striped over the empires' fills: green for one going
 * to an empire, red and slanting the other way for one becoming unowned. Between the stripes the
 * map shows as it is, so the owner's colour stays readable, and an unowned system's stripes have
 * gaps. The stripes are fixed to the map. An outline rings each area, which one system can be too
 * small to show a whole stripe in.
 *
 * Each fate's area is traced as a precursor's region is, on the plane, and again when the marks,
 * the systems or the border defines change. The client keeps only the latest request waiting, so a
 * long stroke doesn't queue one for every system it reaches.
 */
export class TerritoryMarksLayer implements MapLayer {
  readonly id = "territoryMarks" as const;
  readonly container = new Container({ label: "marks" });
  private readonly fills: Record<Fate, Graphics> = {
    given: new Graphics({ label: "given" }),
    unowned: new Graphics({ label: "unowned" }),
  };
  private readonly edges: Record<Fate, Graphics> = {
    given: new Graphics({ label: "givenEdge" }),
    unowned: new Graphics({ label: "unownedEdge" }),
  };
  private outlines = new Map<Fate, Region>();
  private ctx: RenderContext = EMPTY_CONTEXT;
  private marks: Marks = NO_MARKS;
  private ground: Ground = new Map();
  private border: BorderDefines | null = null;
  private period = stripePeriod(1);
  private unit = strokeUnit(1);
  /** Bumped with every request, so an answer that was overtaken is dropped. */
  private epoch = 0;
  private destroyed = false;

  constructor(private readonly client: TerritoryClient = new InlineTerritoryClient()) {
    for (const drawn of [this.fills, this.edges]) {
      this.container.addChild(drawn.given, drawn.unowned);
    }
    client.onReply((reply) => this.onReply(reply));
  }

  rebuild(ctx: RenderContext): void {
    this.ctx = ctx;
    if (this.marks.size > 0 && ctx.border !== this.border) this.ask();
  }

  applyDelta(d: GalaxyDelta): void {
    if (this.marks.size > 0 && groundMoved(this.ground, d)) this.ask();
  }

  setTerritoryMarks(marks: Marks): void {
    if (marks === this.marks) return;
    this.marks = marks;
    if (marks.size > 0) {
      this.ask();
      return;
    }
    // An answer still to come is for marks that are gone.
    this.epoch++;
    this.outlines = new Map();
    this.paint();
  }

  onViewport(cam: Camera): void {
    const period = stripePeriod(cam.scale);
    if (period !== this.period) {
      this.period = period;
      this.paintStripes();
    }
    const unit = strokeUnit(cam.scale);
    if (unit !== this.unit) {
      this.unit = unit;
      this.paintEdges();
    }
  }

  setVisible(v: boolean): void {
    this.container.visible = v;
  }

  destroy(): void {
    this.destroyed = true;
    this.client.destroy();
    this.container.destroy({ children: true });
  }

  private ask(): void {
    this.border = this.ctx.border;
    this.ground = groundOf(this.ctx.systems.values());
    const systems: Record<Fate, number[]> = { given: [], unowned: [] };
    for (const [id, to] of this.marks) systems[to === "unowned" ? "unowned" : "given"].push(id);
    const groups = FATES.map((fate, key): [number, number[]] => [key, systems[fate]]);
    this.epoch++;
    this.client.regions(
      this.ground.values(),
      territoryParams(this.border),
      groups.filter(([, ids]) => ids.length > 0),
      this.epoch,
    );
  }

  private onReply(reply: Reply): void {
    if (this.destroyed || reply.kind !== "regions" || reply.epoch !== this.epoch) return;
    this.outlines = new Map(reply.outlines.map(([key, { outline }]) => [FATES[key], outline]));
    this.paint();
  }

  private paint(): void {
    this.paintStripes();
    this.paintEdges();
  }

  private paintEdges(): void {
    for (const fate of FATES) {
      const g = this.edges[fate];
      g.clear();
      const outline = this.outlines.get(fate);
      if (outline === undefined) continue;
      strokeInside(g, outline, { ...CASING, width: CASING_PX * this.unit });
      strokeInside(g, outline, { color: STRIPES[fate].color, width: LINE_PX * this.unit });
    }
  }

  private paintStripes(): void {
    for (const fate of FATES) {
      const g = this.fills[fate];
      g.clear();
      const outline = this.outlines.get(fate);
      if (outline === undefined) continue;
      const { color, slant } = STRIPES[fate];
      fillRegion(g, outline, stripedFill(color, STRIPE_ALPHA, this.period, slant));
    }
  }
}
