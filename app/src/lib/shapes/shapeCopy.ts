import { msg, t, type MessageKey, type MessageRef } from "../i18n";
import { shortcutLabel } from "../keys";
import { listedMessage } from "../systemsBatch";
import { listed } from "../text";
import type { OptionCopy } from "../toolCopy";
import { PLACEMENT_RULES, type PlacementPath } from "../placement/rules";
import { specOf } from "./specs";
import type {
  Arrangement,
  ArrangeLanes,
  Fill,
  FillChoice,
  FillKind,
  GalaxyFrame,
  Lattice,
  PendingShape,
  ShapePreview,
} from "./types";

/** Each fill choice in the options panel's row: its name, what it does, and the kind of fill it lays. */
const FILL_CHOICE_ROWS: Record<FillChoice, OptionCopy & { kind: FillKind }> = {
  outline: {
    label: "shapes.fill.outline_label",
    hint: "shapes.fill.outline_hint",
    kind: "outline",
  },
  scattered: {
    label: "shapes.fill.scattered_label",
    hint: "shapes.fill.scattered_hint",
    kind: "scattered",
  },
  square: { label: "shapes.fill.square_label", hint: "shapes.fill.square_hint", kind: "grid" },
  hex: { label: "shapes.fill.hex_label", hint: "shapes.fill.hex_hint", kind: "grid" },
};

/** Every fill choice, in the row's order. */
export const FILL_CHOICES = Object.keys(FILL_CHOICE_ROWS) as FillChoice[];

/** Every lattice: the choices that lay a grid, each named for its lattice. */
export const LATTICES = FILL_CHOICES.filter(
  (c): c is Lattice => FILL_CHOICE_ROWS[c].kind === "grid",
);

/** A fill choice's name: "Hex grid". */
export function fillChoiceLabel(choice: FillChoice): string {
  return t(FILL_CHOICE_ROWS[choice].label);
}

/** What a fill choice does, for its tooltip. */
export function fillChoiceHint(choice: FillChoice): string {
  return t(FILL_CHOICE_ROWS[choice].hint);
}

/** A section of the Shape tool's options panel. */
export type ShapeSection = "shape" | "fill" | "form" | "systems" | "lanes";

/** Each section's heading, in the panel's order. */
export const SHAPE_SECTION_HEADINGS: Record<ShapeSection, MessageKey> = {
  shape: "shapes.section.shape",
  fill: "shapes.section.fill",
  form: "shapes.section.form",
  systems: "shapes.section.systems",
  lanes: "shapes.section.lanes",
};

/** Every section, in the panel's order. */
export const SHAPE_SECTIONS = Object.keys(SHAPE_SECTION_HEADINGS) as ShapeSection[];

/** The Shape tool's own options, beyond the kind's fields, the extras and the lane options it shares with the brushes. */
export type ShapeOption =
  | "size"
  | "small"
  | "whole"
  | "systems"
  | "selected"
  | "density"
  | "spacing"
  | "edge"
  | "follow"
  | "centre"
  | "spokes"
  | "skipNear"
  | "stars"
  | "shuffle"
  | "exact"
  | "centreAt"
  | "together"
  | "alsoOuter"
  | "galaxyForm"
  | "symmetry";

export const SHAPE_OPTIONS: Record<ShapeOption, OptionCopy> = {
  size: { label: "shapes.option.size.label", hint: "shapes.option.size.hint" },
  small: { label: "shapes.option.small.label", hint: "shapes.option.small.hint" },
  whole: { label: "shapes.option.whole.label", hint: "shapes.option.whole.hint" },
  systems: { label: "shapes.option.systems.label", hint: "shapes.option.systems.hint" },
  selected: { label: "shapes.option.selected.label", hint: "shapes.option.selected.hint" },
  density: { label: "shapes.option.density.label", hint: "shapes.option.density.hint" },
  spacing: { label: "shapes.option.spacing.label", hint: "shapes.option.spacing.hint" },
  edge: { label: "shapes.option.edge.label", hint: "shapes.option.edge.hint" },
  follow: { label: "shapes.option.follow.label", hint: "shapes.option.follow.hint" },
  centre: { label: "shapes.option.centre.label", hint: "shapes.option.centre.hint" },
  spokes: { label: "shapes.option.spokes.label", hint: "shapes.option.spokes.hint" },
  skipNear: { label: "shapes.option.skip_near.label", hint: "shapes.option.skip_near.hint" },
  stars: { label: "shapes.option.stars.label", hint: "shapes.option.stars.hint" },
  shuffle: { label: "shapes.option.shuffle.label", hint: "shapes.option.shuffle.hint" },
  exact: { label: "shapes.option.exact.label", hint: "shapes.option.exact.hint" },
  centreAt: { label: "shapes.option.centre_at.label", hint: "shapes.option.centre_at.hint" },
  together: { label: "shapes.option.together.label", hint: "shapes.option.together.hint" },
  alsoOuter: { label: "shapes.option.also_outer.label", hint: "shapes.option.also_outer.hint" },
  galaxyForm: { label: "shapes.option.galaxy_form.label", hint: "shapes.option.galaxy_form.hint" },
  symmetry: { label: "shapes.option.symmetry.label", hint: "shapes.option.symmetry.hint" },
};

/** The Symmetry option's tooltip, naming the key that toggles symmetry. */
export function symmetryHint(): string {
  return t(SHAPE_OPTIONS.symmetry.hint, { key: shortcutLabel("toggleSymmetry") });
}

/** The tooltip on each star class's box under A mix…. */
export const MIX_CLASS_HINT: MessageKey = "shapes.mix_class_hint";

/** The tooltip on the Place button while it can place. */
export const PLACE_HINT: MessageKey = "shapes.place_hint";

/** The tooltip on the Arrange button while it can arrange. */
export const ARRANGE_HINT: MessageKey = "shapes.arrange_hint";

/** The kind of fill a choice lays. */
export function fillKindOf(choice: FillChoice): FillKind {
  return FILL_CHOICE_ROWS[choice].kind;
}

/** The choice that shows `fill`: its kind, or a grid's lattice. */
export function fillChoiceOf(fill: Fill): FillChoice {
  return fill.kind === "grid" ? fill.lattice : fill.kind;
}

/** What the cap warning says, by where the shape goes. */
const CAP_WARNING: Record<PlacementPath, MessageKey> = {
  statements: "shapes.warning.capped_statements",
  rolled: "shapes.warning.capped_rolled",
};

/** The warning that `overlaps` systems of the preview overlap others on the map. */
function overlapWarning(overlaps: number): string {
  return t("shapes.warning.overlap", { n: overlaps });
}

/** The status bar's words for a pending shape: what it adds, then each thing it leaves out. */
export interface ShapeStatus {
  /** "Circle · 22 systems, 22 lanes". */
  summary: string;
  /** "2 left out, too close to existing systems", "3 past the edge", one per kind of warning. */
  warnings: readonly string[];
}

/** Shares of the galaxy's width a line is read as, when it is within two points of one. */
const ACROSS: ReadonlyArray<readonly [number, MessageKey]> = [
  [1 / 4, "shapes.across.quarter"],
  [1 / 3, "shapes.across.third"],
  [1 / 2, "shapes.across.half"],
  [2 / 3, "shapes.across.two_thirds"],
  [3 / 4, "shapes.across.three_quarters"],
  [1, "shapes.across.all"],
];

/** How far across the galaxy a line `share` of its width long reaches, in words. */
function acrossWords(share: number): string {
  const named = ACROSS.find(([at]) => Math.abs(share - at) <= 0.02);
  return named
    ? t(named[1])
    : t("shapes.across.percent", { percent: String(Math.round(share * 100)) });
}

/** The readout beside the rim handle: "40% of the galaxy · 24 systems". */
export function shapeReadout(
  pending: PendingShape,
  preview: ShapePreview,
  frame: GalaxyFrame,
): string {
  const share = specOf(pending.shape).size(pending.shape) / frame.radius;
  const size =
    pending.shape.kind === "line"
      ? acrossWords(share)
      : t("shapes.readout.of_galaxy", { percent: String(Math.round(share * 100)) });
  return t("shapes.readout.line", {
    size,
    systems: msg("counts.system", { n: preview.points.length }),
  });
}

/** What the status bar says while `pending` waits to take `path` into the document. */
export function shapeStatus(
  pending: PendingShape,
  preview: ShapePreview,
  path: PlacementPath,
): ShapeStatus {
  if (preview.arranged) return arrangeStatus(pending, preview, preview.arranged);
  const { points, pairs, left, outside, overlaps, crowded, capped, interleaved } = preview;
  const summary = t("shapes.status.summary", {
    shape: t(specOf(pending.shape).label),
    systems: msg("counts.system", { n: points.length }),
    lanes: msg("counts.lane", { n: pairs.length }),
  });
  const warnings: string[] = [];
  if (left.length > 0) warnings.push(t("shapes.warning.left_near_existing", { n: left.length }));
  if (outside.length > 0) warnings.push(t("shapes.warning.past_edge", { n: outside.length }));
  if (crowded > 0) warnings.push(t("shapes.warning.left_near_each_other", { n: crowded }));
  if (overlaps > 0) warnings.push(overlapWarning(overlaps));
  if (capped) {
    warnings.push(t(CAP_WARNING[path], { n: PLACEMENT_RULES[path].cap }));
  }
  if (interleaved !== null) {
    warnings.push(t("shapes.warning.interleaved", { n: interleaved }));
  }
  return { summary, warnings };
}

/** The history line before `placeSystems` adds the counts: "Placed a ring of {systems}". */
export function placeLead(pending: PendingShape): MessageRef {
  return msg("ops.placed_shape", {
    shape: specOf(pending.shape).noun(pending.shape, pending.fill),
  });
}

/** The Place button's label: "Place 22 systems". */
export function placeLabel(preview: ShapePreview): string {
  return t("shapes.place_label", { systems: msg("counts.system", { n: preview.points.length }) });
}

/** Why Arrange is off under symmetry. */
export const ARRANGE_SYMMETRY: MessageKey = "shapes.arrange.symmetry";

/** Why Arrange needs a selection of two or more. */
export const ARRANGE_NEEDS_TWO: MessageKey = "shapes.arrange.needs_two";

/** Why Arrange refuses a selection past `cap`. */
export function arrangeOverCap(cap: number): string {
  return t("shapes.arrange.over_cap", { n: cap });
}

/** Why a fill is refused when even its closest spacing holds fewer than `n` systems. */
export function arrangeTooSmall(n: number): string {
  return t("shapes.arrange.too_small", { systems: msg("counts.system", { n }) });
}

/**
 * Why `n` systems can't be arranged when only `fit` points fit, naming what kept the rest out:
 * "Only 5 of 7 systems fit: 2 too close to other systems. Move or resize the shape." A fill drops
 * its points past the edge uncounted, so those missing for no other reason count as past it.
 */
export function arrangeShortfall(
  n: number,
  fit: number,
  { left, outside, crowded }: Pick<ShapePreview, "left" | "outside" | "crowded">,
): string {
  const pastEdge = Math.max(outside.length, n - fit - left.length - crowded);
  const why = [
    left.length > 0 ? t("shapes.arrange.short_near_others", { n: left.length }) : null,
    pastEdge > 0 ? t("shapes.warning.past_edge", { n: pastEdge }) : null,
    crowded > 0 ? t("shapes.arrange.short_near_each_other", { n: crowded }) : null,
  ].filter((w): w is string => w !== null);
  return t("shapes.arrange.shortfall", { n: fit, total: n, why: listed(why, "and") });
}

/** Each choice of what Arrange does with the lanes between selected systems: its name and what it does. */
const ARRANGE_LANE_ROWS: Record<ArrangeLanes, { label: MessageKey; title: MessageKey }> = {
  keep: { label: "shapes.arrange.lanes_keep_label", title: "shapes.arrange.lanes_keep_title" },
  rebuild: {
    label: "shapes.arrange.lanes_rebuild_label",
    title: "shapes.arrange.lanes_rebuild_title",
  },
  clear: { label: "shapes.arrange.lanes_clear_label", title: "shapes.arrange.lanes_clear_title" },
};

/** Every lane choice of Arrange, in the row's order. */
export const ARRANGE_LANE_CHOICES = Object.keys(ARRANGE_LANE_ROWS) as ArrangeLanes[];

/** A lane choice's name and what it does. */
export function arrangeLaneRow(choice: ArrangeLanes): { label: MessageKey; title: MessageKey } {
  return ARRANGE_LANE_ROWS[choice];
}

/**
 * The history line of an arrangement into `pending`, with the lanes it cut and added where there
 * are any: "Arranged 7 systems in a ring, cut 3 lanes and added 7 lanes".
 */
export function arrangeDescription(
  pending: PendingShape,
  { count, cut, added }: Arrangement,
): MessageRef {
  const { shape, fill } = pending;
  const lead = msg("ops.arranged", {
    systems: msg("counts.system", { n: count }),
    shape: specOf(shape).noun(shape, fill),
  });
  const outer = outerCuts(pending, cut);
  const lanes = (n: number) => msg("counts.lane", { n });
  const parts = [
    cut.length > 0
      ? outer > 0
        ? msg("ops.cut_lanes_outer", { lanes: lanes(cut.length), n: outer })
        : msg("ops.cut_lanes", { lanes: lanes(cut.length) })
      : null,
    added.length > 0 ? msg("ops.added_lanes", { lanes: lanes(added.length) }) : null,
  ].filter((p): p is MessageRef => p !== null);
  return listedMessage([lead, ...parts]);
}

/** How many of `cut` run from an arranged system out to one `pending` doesn't arrange. */
function outerCuts(pending: PendingShape, cut: Arrangement["cut"]): number {
  if (pending.purpose.kind !== "arrange") return 0;
  const ids = new Set(pending.purpose.ids);
  return cut.filter(([a, b]) => !ids.has(a) || !ids.has(b)).length;
}

/** The Place button's label in Arrange: "Arrange 7 systems". */
export function arrangeLabel(count: number): string {
  return t("shapes.arrange.label", { systems: msg("counts.system", { n: count }) });
}

/** What the status bar says while `pending` waits to arrange the selection. */
function arrangeStatus(
  pending: PendingShape,
  preview: ShapePreview,
  { count, cut, added, crossing, refusal }: Arrangement,
): ShapeStatus {
  const outer = outerCuts(pending, cut);
  const parts = [
    cut.length > 0
      ? t(outer > 0 ? "shapes.status.lanes_out_outer" : "shapes.status.lanes_out", {
          lanes: msg("counts.lane", { n: cut.length }),
          n: outer,
        })
      : null,
    added.length > 0
      ? t("shapes.status.lanes_in", { lanes: msg("counts.lane", { n: added.length }) })
      : null,
  ].filter((p): p is string => p !== null);
  const lanes = parts.length > 0 ? listed(parts, "comma") : t("shapes.status.lanes_kept");
  const summary = t("shapes.status.arrange_summary", {
    shape: t(specOf(pending.shape).label),
    arrange: arrangeLabel(count),
    lanes,
  });
  const warnings: string[] = [];
  if (refusal !== null) warnings.push(refusal);
  if (crossing.length > 0) {
    warnings.push(t("shapes.warning.would_cross", { n: crossing.length }));
  }
  if (refusal === null && preview.overlaps > 0) {
    warnings.push(overlapWarning(preview.overlaps));
  }
  return { summary, warnings };
}
