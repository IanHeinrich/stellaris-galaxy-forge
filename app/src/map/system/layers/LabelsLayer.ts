import { Container } from "pixi.js";
import { NO_MARKS } from "../../../lib/details/layout";
import type { Pt } from "../../../lib/geometry/pt";
import { onTextures, requestTextures } from "../../../lib/visual/textures";
import type { Camera } from "../../Camera";
import { queuedTextures } from "../../layers/details/cell";
import type { Tip } from "../../layers/details/Hover";
import type { FlagContext } from "../../layers/details/ownerFlag";
import type { SceneBody } from "../bodies";
import { EMPTY_SYSTEM_CONTEXT, type SystemContext } from "../context";
import { drawnDisc, drawnPoint, drawnWormhole, reachKeys } from "../geometry";
import { idOf, plateUnder, type PlatePick } from "../picking";
import type { SceneStructure } from "../structures/structure";
import type { SceneWormhole } from "../wormholes";
import {
  dressBodyLabel,
  groupLabels,
  labelledAlike,
  makeBodyLabel,
  rank,
  type BodyLabel,
  type LabelGroups,
} from "./bodyLabels";
import { placeLabels, plateScaleAt, type LabelBox, type LabelItem } from "./labelSlots";
import { drawPlate } from "./plate";
import {
  dressBlock,
  makeStructureLabel,
  markBlocks,
  platedAlike,
  restand,
  structureBlock,
  structurePick,
  structureReach,
  structureTip,
  type StructureLabel,
  type StructurePlatePick,
} from "./structureLabels";
import { NO_HIGHLIGHT, type SceneHighlight, type SystemLayer } from "./SystemLayer";
import {
  dressWormholeLabel,
  labelsName,
  makeWormholeLabel,
  type WormholeLabel,
} from "./wormholeLabels";

/** What the layer slots: a body's label, a wormhole's, or that of a structure on no body. */
type ScenePlate = BodyLabel | WormholeLabel | StructureLabel;

/** The texture keys that change how far a structure or a body of `ctx` reaches. */
export function sceneModels(ctx: Pick<SystemContext, "structures" | "bodies">): Set<string> {
  const keys = new Set<string>();
  for (const s of ctx.structures) if (s.modelKey !== null) keys.add(s.modelKey);
  for (const b of ctx.bodies) for (const key of reachKeys(b.look)) keys.add(key);
  return keys;
}

/** What the labels' tooltips read from `ctx`. */
function tipContext(ctx: SystemContext): FlagContext {
  const { planetClasses, names, templateName, countryName } = ctx;
  return { planetClasses, names, templateName, countryName, table: ctx.ownership.table };
}

/** Whether the tooltips read the same from `a` and `b`. */
function sameTips(a: FlagContext, b: FlagContext): boolean {
  return (Object.keys(a) as (keyof FlagContext)[]).every((key) => a[key] === b[key]);
}

/**
 * Each body's name on a plate centred under it, placed only where it clears the plates already
 * placed, so the lesser ones drop out as the view zooms out. A moon's plate goes under the moon,
 * or, where that is taken, in a column over its planet's plate. With the Details layer on, the
 * body's resources show under its name, or alone where the Labels layer is off. A colony's name
 * shows its owner's flag on the game's plate, and a body's name the icons of its megastructures,
 * dig sites, anomaly and pre-FTL civilisation, each with its tooltip. A name with marks is drawn
 * the size of the galaxy's system name row, a moon's a little smaller. The plates shrink a little
 * as the view zooms out. With the Labels layer on, each wormhole's name shows on a plate under it
 * with its kind's glyph, slotted with the bodies' plates.
 */
export class LabelsLayer implements SystemLayer {
  readonly container = new Container();
  private bodies: readonly SceneBody[] = EMPTY_SYSTEM_CONTEXT.bodies;
  private tips: FlagContext = tipContext(EMPTY_SYSTEM_CONTEXT);
  private detailsShown = EMPTY_SYSTEM_CONTEXT.sceneLayers.details;
  private labelsShown = EMPTY_SYSTEM_CONTEXT.sceneLayers.labels;
  /** The locale its labels were drawn in. */
  private text = EMPTY_SYSTEM_CONTEXT.text;
  private fitRadius = EMPTY_SYSTEM_CONTEXT.layout.fitRadius;
  private labels: BodyLabel[] = [];
  private groups: LabelGroups = groupLabels([]);
  private wormholes: readonly SceneWormhole[] = EMPTY_SYSTEM_CONTEXT.wormholes;
  private wormholeLabels: WormholeLabel[] = [];
  private structures: readonly SceneStructure[] = EMPTY_SYSTEM_CONTEXT.structures;
  /** The model keys of the scene's structures and bodies, whose landing moves plates. */
  private models: ReadonlySet<string> = new Set();
  private structureLabels: StructureLabel[] = [];
  private shown: PlatePick[] = [];
  private shownStructures: StructurePlatePick[] = [];
  private ref: SceneHighlight = NO_HIGHLIGHT;
  /** Whether the hovered body's plate is placed first; see `setHighlighted`. */
  private hoverPinned = false;
  private cam: Camera | null = null;
  private drawnRev = -1;
  private readonly unsubTextures: () => void;

  constructor() {
    this.unsubTextures = onTextures((keys) => {
      this.redress();
      // A model that lands moves the plates under it.
      if (!keys.some((key) => this.models.has(key))) return;
      this.drawnRev = -1;
      this.place();
    });
  }

  /** The plates shown now, for picking. */
  plates(): readonly PlatePick[] {
    return this.shown;
  }

  /** The structure plates shown now, for picking. */
  structurePlates(): readonly StructurePlatePick[] {
    return this.shownStructures;
  }

  /**
   * The tooltip of the resource under the screen point on the shown plate of `target`, a
   * megastructure, saying the figure is the type's base output; null for none.
   */
  structureTipAt(target: { kind: string; id: number }, sx: number, sy: number): Tip | null {
    return this.cam ? structureTip(this.shownStructures, target, this.cam, sx, sy) : null;
  }

  /**
   * The tooltip of the mark or resource under the screen point on `body`'s shown label; null for
   * none, and where another body's disc or plate is what the pointer is over.
   */
  tipAt(body: number, sx: number, sy: number): Tip | null {
    const cam = this.cam;
    if (!cam) return null;
    const plate = this.shown.find((p) => p.id === body);
    const label = this.labels.find((l) => l.body.placement.id === body);
    if (!plate || !label || plateUnder([plate], cam, { x: sx, y: sy }) === null) return null;
    const top = cam.worldToScreen(plate.x, plate.y);
    const k = plateScaleAt(cam, this.fitRadius) * label.scale;
    const x = (sx - top.x) / k;
    const y = (sy - top.y) / k;
    return label.marks?.tipAt(x, y) ?? label.resources?.tipAt(x, y) ?? null;
  }

  rebuild(ctx: SystemContext): void {
    const switched =
      ctx.sceneLayers.details !== this.detailsShown ||
      ctx.sceneLayers.labels !== this.labelsShown ||
      ctx.text !== this.text ||
      !platedAlike(ctx.structures, this.structures);
    this.structures = ctx.structures;
    this.models = sceneModels(ctx);
    if (!switched) {
      const holesMoved = ctx.wormholes !== this.wormholes;
      if (holesMoved) this.labelWormholes(ctx);
      const structuresMoved = restand(this.structureLabels, ctx.structures);
      if (ctx.bodies === this.bodies) {
        if (holesMoved || structuresMoved) {
          this.drawnRev = -1;
          this.place();
        }
        return;
      }
      if (this.move(ctx)) return;
    }
    this.bodies = ctx.bodies;
    this.tips = tipContext(ctx);
    this.detailsShown = ctx.sceneLayers.details;
    this.labelsShown = ctx.sceneLayers.labels;
    this.text = ctx.text;
    this.fitRadius = ctx.layout.fitRadius;
    for (const child of this.container.removeChildren()) child.destroy({ children: true });
    this.wormholeLabels = [];
    const { labels: namesShown, details } = ctx.sceneLayers;
    const bodyIds = new Set(ctx.bodies.map((b) => b.placement.id));
    const standsOn = (s: SceneStructure) => (s.on !== null && bodyIds.has(s.on) ? s.on : null);
    this.labels = ctx.bodies
      .flatMap((body) => {
        const named = namesShown && body.name !== "";
        const rows = details ? body.resources : [];
        const holder = new Container();
        const standing = ctx.structures
          .filter((s) => standsOn(s) === body.placement.id)
          .flatMap((s) => structureBlock(s, namesShown, details, ctx.names, holder) ?? []);
        if (!named && rows.length === 0 && standing.length === 0) {
          holder.destroy({ children: true });
          return [];
        }
        const marks = details ? body.marks : NO_MARKS;
        const label = makeBodyLabel(body, named, rows, marks, ctx.names, standing, holder);
        this.container.addChild(label.holder);
        return [label];
      })
      .sort(rank);
    this.structureLabels = ctx.structures.flatMap((s) => {
      if (standsOn(s) !== null) return [];
      const label = makeStructureLabel(s, namesShown, details, ctx.names);
      if (label) this.container.addChild(label.holder);
      return label ? [label] : [];
    });
    this.groups = groupLabels(this.labels);
    for (const label of this.labels) this.mark(label);
    this.markStructures();
    this.labelWormholes(ctx);
    this.shown = [];
    this.redress();
    this.drawnRev = -1;
    this.place();
  }

  /**
   * A label for each of `ctx`'s wormholes while the Labels layer is on; the same labels, stood at
   * the wormholes' new points, when only where they stand changed.
   */
  private labelWormholes(ctx: SystemContext): void {
    const holes = ctx.sceneLayers.labels ? ctx.wormholes : [];
    this.wormholes = ctx.wormholes;
    if (labelsName(this.wormholeLabels, holes)) {
      this.wormholeLabels.forEach((l, i) => (l.hole = holes[i]));
      return;
    }
    for (const label of this.wormholeLabels) label.holder.destroy({ children: true });
    this.wormholeLabels = holes.map((hole) => {
      const label = makeWormholeLabel(hole);
      this.container.addChild(label.holder);
      this.markWormhole(label);
      return label;
    });
    this.redress();
  }

  /**
   * Stands each label by its body where `ctx` puts it, when nothing a label shows changed; false,
   * with nothing moved, otherwise.
   */
  private move(ctx: SystemContext): boolean {
    if (ctx.bodies.length !== this.bodies.length) return false;
    const byId = new Map(ctx.bodies.map((b) => [b.placement.id, b]));
    const alike = (was: SceneBody) => {
      const now = byId.get(was.placement.id);
      return now !== undefined && labelledAlike(was, now);
    };
    if (!this.bodies.every(alike)) return false;
    const stale =
      !sameTips(this.tips, tipContext(ctx)) ||
      this.labels.some((l) => byId.get(l.body.placement.id)?.planet !== l.body.planet);
    this.bodies = ctx.bodies;
    this.fitRadius = ctx.layout.fitRadius;
    for (const label of this.labels) label.body = byId.get(label.body.placement.id)!;
    this.groups = groupLabels(this.labels);
    if (stale) {
      this.tips = tipContext(ctx);
      this.redress();
    }
    this.drawnRev = -1;
    this.place();
    return true;
  }

  /**
   * The resource icons and name marks once they have landed, and their abbreviations and glyphs
   * where they cannot load. Asks for them again after the cache was cleared, as when game data
   * reloads.
   */
  private redress(): void {
    const wanted = new Set<string>();
    const tex = queuedTextures(wanted);
    for (const label of this.labels) dressBodyLabel(label, this.tips, tex);
    for (const { block } of this.structureLabels) dressBlock(block, this.tips.names, tex);
    for (const label of this.wormholeLabels) dressWormholeLabel(label, tex);
    if (wanted.size > 0) requestTextures(wanted);
  }

  /** Each structure plate drawn hovered while the pointer is on its structure. */
  private markStructures(): void {
    const blocks = [
      ...this.labels.flatMap((l) => l.blocks),
      ...this.structureLabels.map((l) => l.block),
    ];
    markBlocks(blocks, this.ref.hover);
  }

  setHighlighted(ref: SceneHighlight): void {
    const was = this.ref;
    const hovered = idOf(ref.hover, "body");
    const wasHovered = idOf(was.hover, "body");
    const hoverMoved = hovered !== wasHovered;
    const changed = hoverMoved || ref.selectedBody !== was.selectedBody;
    if (hoverMoved) {
      // Only a hidden plate is brought out: a shown one may be under the pointer, and pinning could move it away.
      this.hoverPinned = hovered !== null && !this.shown.some((plate) => plate.id === hovered);
    }
    this.ref = ref;
    if (ref.hover !== was.hover) this.markStructures();
    const holeSelected = ref.selectedWormhole !== was.selectedWormhole;
    if (idOf(ref.hover, "wormhole") !== idOf(was.hover, "wormhole") || holeSelected) {
      for (const label of this.wormholeLabels) this.markWormhole(label);
    }
    if (holeSelected && !changed) this.place();
    if (!changed) return;
    const touched = [wasHovered, was.selectedBody, hovered, ref.selectedBody];
    for (const label of this.labels) {
      if (touched.includes(label.body.placement.id)) this.mark(label);
    }
    this.place();
  }

  private mark({ body, plate }: BodyLabel): void {
    if (!plate) return;
    const id = body.placement.id;
    const hovered = idOf(this.ref.hover, "body");
    const state = id === this.ref.selectedBody ? "selected" : id === hovered ? "hovered" : "rest";
    drawPlate(plate, state);
  }

  private markWormhole({ hole, plate }: WormholeLabel): void {
    const state =
      hole.id === this.ref.selectedWormhole
        ? "selected"
        : hole.id === idOf(this.ref.hover, "wormhole")
          ? "hovered"
          : "rest";
    drawPlate(plate, state);
  }

  onViewport(cam: Camera): void {
    this.cam = cam;
    if (cam.rev === this.drawnRev) return;
    this.place();
  }

  private place(): void {
    const cam = this.cam;
    if (!cam) return;
    this.drawnRev = cam.rev;
    const k = plateScaleAt(cam, this.fitRadius);
    const { heads, moonsOf } = this.groups;
    const moonsOfLabel = (l: BodyLabel) => moonsOf.get(l.body.placement.id) ?? [];
    const hovered = idOf(this.ref.hover, "body");
    const pinned = (l: BodyLabel) => {
      const id = l.body.placement.id;
      return id === this.ref.selectedBody || (this.hoverPinned && id === hovered);
    };
    const groupPinned = (l: BodyLabel) => pinned(l) || moonsOfLabel(l).some(pinned);
    const selectedHole = (l: WormholeLabel) => l.hole.id === this.ref.selectedWormhole;

    const item = (label: ScenePlate, point: Pt, r: number): LabelItem<ScenePlate> => {
      const at = cam.worldToScreen(point.x, point.y);
      const scale = k * label.scale;
      return { of: label, x: at.x, y: at.y, r, w: label.w * scale, h: label.h * scale };
    };
    const ofBody = (l: BodyLabel) => {
      const { placement, look } = l.body;
      return item(l, placement, drawnDisc(placement.disc, cam.scale, look) * cam.scale);
    };
    const withMoons = (l: BodyLabel) => ({ ...ofBody(l), moons: moonsOfLabel(l).map(ofBody) });
    const holeReach = drawnWormhole(cam.scale) * cam.scale;
    const ofHole = (l: WormholeLabel) => item(l, l.hole, holeReach);
    const ofStructure = (l: StructureLabel) => {
      const { structure } = l.block;
      return item(l, drawnPoint(structure, cam.scale), structureReach(structure, cam));
    };
    const placed = placeLabels([
      ...this.wormholeLabels.filter(selectedHole).map(ofHole),
      ...heads.filter(groupPinned).map(withMoons),
      ...this.wormholeLabels.filter((l) => !selectedHole(l)).map(ofHole),
      ...heads.filter((l) => !groupPinned(l)).map(withMoons),
      ...this.structureLabels.map(ofStructure),
    ]);
    this.stand(cam, k, placed);
    this.notePicks(cam, k, placed);
  }

  /** Stands each label in its box of `placed` at plate scale `k`, and hides those with none. */
  private stand(cam: Camera, k: number, placed: readonly LabelBox<ScenePlate>[]): void {
    const boxOf = new Map(placed.map((box) => [box.of, box]));
    for (const label of [...this.labels, ...this.structureLabels, ...this.wormholeLabels]) {
      const box = boxOf.get(label);
      label.holder.visible = box !== undefined;
      if (!box) continue;
      const at = cam.screenToWorld(box.x, box.y);
      const size = cam.childScale(k * label.scale);
      label.holder.position.set(at.x, at.y);
      label.holder.scale.set(size.x, size.y);
    }
  }

  /** Keeps where each plate stands for picking: the bodies' own, and every structure's. */
  private notePicks(cam: Camera, k: number, placed: readonly LabelBox<ScenePlate>[]): void {
    const plates: PlatePick[] = [];
    const onBodies: (StructurePlatePick | null)[] = [];
    const alone: (StructurePlatePick | null)[] = [];
    for (const { of: label, x, y, w } of placed) {
      const scale = k * label.scale;
      if ("body" in label) {
        const at = cam.screenToWorld(x, y);
        plates.push({ id: label.body.placement.id, x: at.x, y: at.y, w, h: label.ownH * scale });
        for (const block of label.blocks) onBodies.push(structurePick(block, cam, x, y, w, scale));
      } else if ("block" in label) {
        alone.push(structurePick(label.block, cam, x, y, w, scale));
      }
    }
    this.shown = plates;
    this.shownStructures = [...onBodies, ...alone].filter((pick) => pick !== null);
  }

  destroy(): void {
    this.unsubTextures();
    this.container.destroy({ children: true });
  }
}
