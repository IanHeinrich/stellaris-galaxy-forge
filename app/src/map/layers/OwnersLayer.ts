import { Container, Ticker } from "pixi.js";
import type { GalaxyDelta } from "../../generated/GalaxyDelta";
import type { SpecialKind } from "../../generated/SpecialKind";
import type { SystemNode } from "../../generated/SystemNode";
import { territoryParams, type TerritorySystem } from "../../lib/geometry/territory";
import type { Pt } from "../../lib/geometry/pt";
import type { BandWidths, Reply, Shape } from "../../lib/geometry/territories";
import { InlineTerritoryClient, type TerritoryClient } from "../../lib/geometry/territoryClient";
import { ownerTerritoryKind } from "../../lib/empires/ownership";
import type { Camera } from "../Camera";
import { regionsShown } from "../../lib/empires/precursors";
import { EMPTY_CONTEXT, type RenderContext } from "../RenderContext";
import { EmpireLabels } from "./EmpireLabels";
import { sameKeys, type MapLayer } from "./MapLayer";
import { restrokeStale, strokeUnit } from "./regionPainter";
import { Territory, type TerritoryPlanes } from "./Territory";
import { TerritoryLook } from "./territoryLook";

/** How strongly the territories and their names show under the precursor regions. */
const UNDER_PRECURSORS_ALPHA = 0.2;

/**
 * The game's territories: each owner's region from the composed ownership, its corners rounded,
 * filled with its second flag colour and outlined with its first, both as they look on the
 * game's map at the camera's distance. Each separate piece of a region shows the empire's flag
 * symbol over its name, in world units, in the widest room the piece has; they fade out a moment
 * after system names appear. A marauder clan's badge shows a skull in place of a flag. The regions
 * come from the client, a beat later when it is a worker; a delta recomputes only the owners it
 * can have changed.
 */
export class OwnersLayer implements MapLayer {
  readonly id = "owners" as const;
  readonly container = new Container();
  /** The painted regions, hidden with the layer; the emphasis between them and the badges stays. */
  private readonly territories = new Container({ label: "territories" });
  private readonly planes: TerritoryPlanes = {
    gaps: new Container({ label: "gaps" }),
    fills: new Container({ label: "fills" }),
    edges: new Container({ label: "edges" }),
    emphases: new Container({ label: "emphases" }),
  };
  private readonly look = new TerritoryLook();
  private readonly labels: EmpireLabels;
  /** The empire names and emblems, above the lanes and stars as in the game. */
  readonly overlay: Container;
  private emphasised = new Set<number>();
  private shownKinds: ReadonlySet<SpecialKind> = new Set();
  private ctx: RenderContext = EMPTY_CONTEXT;
  /** The owner of every system as last sent to the client, hidden ones taken off. */
  private owners: ReadonlyMap<number, number> = EMPTY_CONTEXT.owners;
  private readonly shapes = new Map<number, Territory>();
  /** The band widths last asked of the client. */
  private widths: BandWidths = { band: 0, seam: 0 };
  private view: number[] = [-Infinity, -Infinity, Infinity, Infinity];
  private restroking = false;
  private shown = true;
  private clansShown = true;
  /** Bumped with every reset so a reply to an earlier galaxy is told apart and dropped. */
  private epoch = 0;
  private destroyed = false;

  constructor(private readonly client: TerritoryClient = new InlineTerritoryClient()) {
    const { gaps, fills, edges, emphases } = this.planes;
    fills.alpha = this.look.fillAlpha();
    this.labels = new EmpireLabels();
    this.overlay = this.labels.container;
    this.territories.addChild(gaps, fills, edges);
    this.container.addChild(this.territories, emphases);
    client.onReply((reply) => this.onReply(reply));
  }

  rebuild(ctx: RenderContext): void {
    const prev = this.ctx;
    this.ctx = ctx;
    this.labels.setContext(ctx);
    const under = regionsShown(ctx.precursors);
    this.territories.alpha = under ? UNDER_PRECURSORS_ALPHA : 1;
    this.labels.setDim(under ? UNDER_PRECURSORS_ALPHA : 1);
    if (under !== this.look.underPrecursors) {
      this.look.underPrecursors = under;
      this.planes.gaps.visible = !under;
      for (const [id, shape] of this.shapes) this.paint(id, shape);
    }
    if (
      ctx.galaxy !== prev.galaxy ||
      ctx.kind !== prev.kind ||
      ctx.hiddenOwners !== prev.hiddenOwners ||
      ctx.border !== prev.border ||
      (ctx.table !== prev.table && !sameKeys(ctx.table, prev.table))
    ) {
      this.recompute();
      this.refreshEmphasis();
      return;
    }
    if (ctx.table !== prev.table) {
      for (const [id, shape] of this.shapes) this.paint(id, shape);
      this.labels.retextAll();
      this.refreshEmphasis();
    }
    if (ctx.table !== prev.table || ctx.special !== prev.special) {
      this.labels.placeAll();
      this.labels.layout();
    }
    if (ctx.table === prev.table && ctx.countryTypes !== prev.countryTypes) this.refreshEmphasis();
    if (ctx.hiddenCountries !== prev.hiddenCountries) {
      this.refreshHidden();
      this.labels.layout();
    }
  }

  /** The delta's systems, and any whose composed owner it changed without touching them. */
  applyDelta(d: GalaxyDelta): void {
    const ids = new Set(d.systems.map((s) => s.id));
    const owners = this.hiddenTakenOff(this.ctx.owners);
    if (owners !== this.owners) {
      for (const [id, owner] of owners) if (this.owners.get(id) !== owner) ids.add(id);
      for (const id of this.owners.keys()) if (!owners.has(id)) ids.add(id);
    }
    this.owners = owners;
    const changed: TerritorySystem[] = [];
    for (const id of ids) {
      const s = this.ctx.systems.get(id);
      if (s) changed.push(this.territorySystem(s));
    }
    this.client.apply(changed, d.removed ?? [], this.epoch);
  }

  onViewport(cam: Camera): void {
    this.view = cam.worldBounds();
    const unit = strokeUnit(cam.scale);
    if (unit !== this.look.unit) {
      this.look.unit = unit;
      this.planes.fills.alpha = this.look.fillAlpha();
      for (const shape of this.shapes.values()) shape.tint();
      const widths = this.look.bandWidths();
      if (widths.band !== this.widths.band || widths.seam !== this.widths.seam) {
        this.widths = widths;
        this.client.band(widths, this.epoch);
      }
      if (!this.restroking && this.shapes.size > 0) {
        this.restroking = true;
        Ticker.shared.add(this.restrokeTick, this);
      }
    }
    this.labels.onViewport(cam.scale);
  }

  /** The countries' territories go with the layer; the emphasis of the kinds shown as points of interest stays. */
  setVisible(v: boolean): void {
    this.shown = v;
    this.applyVisibility();
  }

  /** The clans' territories go with the marauder clans layer, whatever this one is set to. */
  setClansShown(v: boolean): void {
    this.clansShown = v;
    this.applyVisibility();
  }

  setShownKinds(kinds: ReadonlySet<SpecialKind>): void {
    this.shownKinds = kinds;
    this.refreshEmphasis();
  }

  destroy(): void {
    this.destroyed = true;
    this.client.destroy();
    Ticker.shared.remove(this.restrokeTick, this);
    this.container.destroy({ children: true });
    this.labels.destroy();
  }

  ownerAt(at: Pt): number | null {
    for (const [id, shape] of this.shapes) if (shape.paintedAt(at)) return id;
    return null;
  }

  private applyVisibility(): void {
    this.territories.visible = this.shown || this.clansShown;
    this.labels.setShown(this.shown);
    this.container.visible = this.shown || this.clansShown || this.emphasised.size > 0;
    this.refreshHidden();
  }

  /** The composed owners with every system the map is hiding the owner of taken off. */
  private hiddenTakenOff(owners: ReadonlyMap<number, number>): ReadonlyMap<number, number> {
    const hidden = this.ctx.hiddenOwners;
    if (hidden.size === 0) return owners;
    const out = new Map(owners);
    for (const id of hidden) out.delete(id);
    return out;
  }

  private territorySystem(s: SystemNode): TerritorySystem {
    return {
      id: s.id,
      x: s.x,
      y: s.y,
      owner: this.owners.get(s.id) ?? null,
      lanes: s.lanes,
    };
  }

  /** Every owner in the table gets a territory; the other owners' systems only clip. */
  private recompute(): void {
    this.epoch++;
    this.owners = this.hiddenTakenOff(this.ctx.owners);
    const systems = [...this.ctx.systems.values()].map((s) => this.territorySystem(s));
    this.widths = this.look.bandWidths();
    const params = territoryParams(this.ctx.border);
    this.client.reset(systems, params, this.ctx.table.keys(), this.widths, this.epoch);
  }

  /**
   * A reset answers for the whole galaxy, an apply for the countries it touched, and a band
   * request for the countries whose band it changed.
   */
  private onReply(reply: Reply): void {
    if (this.destroyed || reply.epoch < this.epoch || reply.kind === "regions") return;
    if (reply.kind === "band") {
      for (const [id, banding] of reply.bands) this.shapes.get(id)?.reband(banding);
      return;
    }
    if (reply.kind === "reset") {
      const kept = new Set(reply.shapes.map(([id]) => id));
      for (const id of [...this.shapes.keys()]) if (!kept.has(id)) this.remove(id);
    } else {
      for (const id of reply.removed) this.remove(id);
    }
    for (const [id, shape] of reply.shapes) this.show(id, shape);
    this.labels.layout();
  }

  private show(id: number, traced: Shape): void {
    let shape = this.shapes.get(id);
    if (!shape) {
      shape = new Territory(this.planes, this.look);
      this.shapes.set(id, shape);
    }
    shape.reshape(traced);
    this.labels.set(id, traced.seats);
    this.paint(id, shape);
    shape.drawEmphasis(this.emphasised.has(id));
    this.applyHidden(id, shape);
  }

  /** The eye in the Empires list: a hidden country keeps its shape but paints nothing. */
  private refreshHidden(): void {
    for (const [id, shape] of this.shapes) this.applyHidden(id, shape);
    this.labels.refreshVisibility();
  }

  private applyHidden(id: number, shape: Territory): void {
    const listed = !this.ctx.hiddenCountries.has(id);
    shape.setShown(listed && (this.isClan(id) ? this.clansShown : this.shown), listed);
  }

  private isClan(id: number): boolean {
    return this.ctx.table.get(id)?.kind === "marauder_clan";
  }

  private remove(id: number): void {
    const shape = this.shapes.get(id);
    if (!shape) return;
    shape.destroy();
    this.shapes.delete(id);
    this.labels.remove(id);
  }

  private paint(id: number, shape: Territory): void {
    const colors = this.ctx.table.get(id)?.colors;
    if (colors) shape.paint(colors);
  }

  /**
   * Restrokes the territories drawn at another unit than the camera's, those in view first,
   * until the frame's budget is spent; the rest wait for the next frame. The cost is counted
   * in outline points, because the strokes are tessellated when the frame renders.
   */
  private restrokeTick(): void {
    const done = restrokeStale(this.shapes, this.look.unit, this.view, (id, shape) => {
      shape.drawEdge();
      shape.drawEmphasis(this.emphasised.has(id));
    });
    if (!done) return;
    this.restroking = false;
    Ticker.shared.remove(this.restrokeTick, this);
  }

  /** Clans and fallen empires are marked by their borders while the special layer shows their kind. */
  private refreshEmphasis(): void {
    const emphasised = new Set<number>();
    for (const entry of this.ctx.table.values()) {
      const kind = ownerTerritoryKind(entry, this.ctx.countryTypes);
      if (kind !== null && this.shownKinds.has(kind)) emphasised.add(entry.id);
    }
    this.emphasised = emphasised;
    for (const [id, shape] of this.shapes) shape.drawEmphasis(emphasised.has(id));
    this.applyVisibility();
  }
}
