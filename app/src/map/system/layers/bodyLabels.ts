import { Container, TextStyle } from "pixi.js";
import { type BodyMarks, marked, sameMarks } from "../../../lib/details/layout";
import type { ResourceRow } from "../../../lib/details/resources";
import type { Names } from "../../../lib/names";
import { MAP_FONT } from "../../../lib/visual/style";
import { NO_TEXTURES, type Textures } from "../../layers/details/cell";
import type { FlagContext } from "../../layers/details/ownerFlag";
import type { ResourceReach, ResourceStyles } from "../../layers/details/resources";
import { NAME_STYLE } from "../../layers/nameWidth";
import type { SceneBody } from "../bodies";
import { bodyTier } from "../geometry";
import { LabelRow } from "./labelRow";
import type { SceneLabel } from "./labelSlots";
import { NameMarks } from "./nameMarks";
import {
  colonyBarReach,
  drawResources,
  nameplate,
  PLAIN_RESOURCE_STYLES,
  PLANET_STYLE,
  RESOURCE_GAP_PX,
  type Nameplate,
  type Plate,
} from "./plate";
import { dressBlock, type StructureBlock } from "./structureLabels";

/**
 * A marked body's label is drawn as the galaxy draws a system's name row, at this share of that
 * row's size, so a moon's reads smaller than its planet's.
 */
const MARKED_LABEL_SCALE = { star: 1, planet: 1, moon: 0.85 } as const;

/** One shared instance each: PixiJS keys a stroked dynamic bitmap font by the style object. */
const STAR_STYLE = new TextStyle({
  fontFamily: MAP_FONT,
  fontSize: 14,
  fontWeight: "600",
  fill: 0xf2f5f9,
  stroke: { color: 0x000000, width: 2 },
});
const MOON_STYLE = new TextStyle({
  fontFamily: MAP_FONT,
  fontSize: 11,
  fill: 0xe4e9ef,
  stroke: { color: 0x000000, width: 2 },
});

/**
 * A body's plate with its name, its resource row, or both, then the blocks of the structures that
 * stand on it, in unscaled pixels from the box's top-left.
 */
export interface BodyLabel extends SceneLabel {
  body: SceneBody;
  /** The blocks of the megastructures and the starbase that stand on it, under its own rows. */
  blocks: StructureBlock[];
  /** How far down the label its own plate and rows reach, the blocks under them left out. */
  ownH: number;
  plate: Plate | null;
  /** The marks about its plate; null for a body with none, or none shown. */
  marks: NameMarks | null;
  /** The resources under its plate; null for a body with none, or none shown. */
  resources: LabelRow | null;
  /** Its resource row's styles; unset for the galaxy row's. */
  resourceStyles: ResourceStyles | undefined;
}

function styleOf(body: SceneBody): TextStyle {
  if (body.placement.star) return STAR_STYLE;
  return body.moon ? MOON_STYLE : PLANET_STYLE;
}

function markedScale(body: SceneBody): number {
  if (body.placement.star) return MARKED_LABEL_SCALE.star;
  return body.moon ? MARKED_LABEL_SCALE.moon : MARKED_LABEL_SCALE.planet;
}

/** Whether `b`'s label reads and ranks as `a`'s does, wherever each stands. */
export function labelledAlike(a: SceneBody, b: SceneBody): boolean {
  return (
    a.name === b.name &&
    a.moon === b.moon &&
    a.colony === b.colony &&
    a.resources === b.resources &&
    sameMarks(a.marks, b.marks) &&
    a.placement.star === b.placement.star &&
    a.placement.disc === b.placement.disc
  );
}

/** Stars first, then planets from the largest, then moons from the largest. */
export function rank(a: BodyLabel, b: BodyLabel): number {
  return bodyTier(a.body) - bodyTier(b.body) || b.body.placement.disc - a.body.placement.disc;
}

/** The galaxy's name and plate for a marked body; a smaller name on a snug plate for another. */
function nameplateOf(body: SceneBody, big: boolean): Nameplate {
  return nameplate(body.name, big ? NAME_STYLE : styleOf(body), big, body.colony);
}

/**
 * One body's label: its name on a plate when `named`, with `marks` about the plate, and under it
 * the resources in `rows`, each icon over its amount, then the plates of the structures in
 * `standing` that stand on it. A named body with marks is drawn at its kind's share of the
 * galaxy's system name row, and a plain one smaller.
 */
export function makeBodyLabel(
  body: SceneBody,
  named: boolean,
  rows: readonly ResourceRow[],
  marks: BodyMarks,
  names: Names,
  standing: readonly StructureBlock[] = [],
  holder: Container = new Container(),
): BodyLabel {
  const big = named && marked(marks);
  const nameplate = named ? nameplateOf(body, big) : null;
  const nameMarks = big && nameplate ? new NameMarks(marks, nameplate.plate.w) : null;
  if (nameplate) {
    if (nameMarks?.under) holder.addChild(nameMarks.under);
    holder.addChild(nameplate.plate.g);
    if (nameMarks) holder.addChild(nameMarks.over);
    holder.addChild(nameplate.name);
  }

  const resourceStyles = big ? undefined : PLAIN_RESOURCE_STYLES;
  let resources: LabelRow | null = null;
  let reach: ResourceReach = { half: 0, height: 0 };
  if (rows.length > 0) {
    resources = new LabelRow("resources");
    reach = drawResources(resources.row, names, NO_TEXTURES, rows, resourceStyles);
    holder.addChild(resources.root);
  }

  const plate = nameplate?.plate ?? null;
  const side = nameMarks?.side ?? 0;
  const top = nameMarks?.above ?? 0;
  const w = Math.max(plate ? plate.w + 2 * side : 0, 2 * reach.half, ...standing.map((b) => b.w));
  let bottom = 0;
  if (nameplate && plate) {
    plate.x = (w - plate.w) / 2;
    plate.g.position.set(0, top);
    const nameX = w / 2 + colonyBarReach(plate.colony) / 2;
    nameplate.name.position.set(nameX, top + nameplate.nameY);
    nameMarks?.place(plate.x, top);
    bottom = top + plate.h;
  }
  const rowY = plate ? bottom + RESOURCE_GAP_PX : 0;
  resources?.root.position.set(w / 2, rowY);
  let h = Math.max(bottom + (nameMarks?.below ?? 0), resources ? rowY + reach.height : 0);
  const ownH = h;
  for (const block of standing) {
    const blockTop = h > 0 ? h + RESOURCE_GAP_PX : 0;
    block.layout(w, blockTop);
    h = blockTop + block.h;
  }
  const scale = big ? markedScale(body) : 1;
  return {
    body,
    holder,
    blocks: [...standing],
    ownH,
    plate,
    marks: nameMarks,
    resources,
    resourceStyles,
    scale,
    w,
    h,
  };
}

/** The labels of a system's bodies as they are slotted: each planet's with its moons'. */
export interface LabelGroups {
  /** The labels of bodies that are not moons of a labelled planet. */
  readonly heads: readonly BodyLabel[];
  /** Each labelled planet's moons' labels, the outermost orbit first. */
  readonly moonsOf: ReadonlyMap<number, readonly BodyLabel[]>;
}

/** Puts each moon's label in a group under its planet's, where its planet has one. */
export function groupLabels(labels: readonly BodyLabel[]): LabelGroups {
  const byId = new Map(labels.map((l) => [l.body.placement.id, l]));
  const parentOf = (l: BodyLabel) => {
    const parent = l.body.placement.parent;
    return l.body.moon && parent !== null && byId.has(parent) ? parent : null;
  };
  const moonsOf = new Map<number, BodyLabel[]>();
  for (const l of labels) {
    const parent = parentOf(l);
    if (parent !== null) moonsOf.set(parent, [...(moonsOf.get(parent) ?? []), l]);
  }
  const orbit = (l: BodyLabel) => l.body.placement.ring?.radius ?? 0;
  for (const moons of moonsOf.values()) moons.sort((a, b) => orbit(b) - orbit(a));
  return { heads: labels.filter((l) => parentOf(l) === null), moonsOf };
}

/** Draws the marks and resource icons of `label` and of the structures on it with the art in `tex`. */
export function dressBodyLabel(label: BodyLabel, tips: FlagContext, tex: Textures): void {
  const { body, blocks, marks, resources, resourceStyles } = label;
  marks?.dress(tex, body.marks, tips);
  for (const block of blocks) dressBlock(block, tips.names, tex);
  if (resources) drawResources(resources.row, tips.names, tex, body.resources, resourceStyles);
}
