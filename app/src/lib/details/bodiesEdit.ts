/**
 * Several bodies of one system edited at once from the selection page: which bodies each field
 * leaves out and why, the deposit and modifier rows it lists with who has each, and the one
 * `Batch` each action sends, with the line that says what it did and what it skipped. Each body
 * is held to the rules its own page keeps, so a batch leaves out the bodies its ops would refuse,
 * and each op is the one its own page sends, built by the caller.
 */
import type { DepositTypeView } from "../../generated/DepositTypeView";
import type { ModifierChoice } from "../../generated/ModifierChoice";
import type { Op } from "../../generated/Op";
import type { PlanetClassView } from "../../generated/PlanetClassView";
import type { PlanetSummary } from "../../generated/PlanetSummary";
import type { StarClassView } from "../../generated/StarClassView";
import { doneIn } from "../systemsBatch";
import { msg, t, type MessageKey, type MessageRef } from "../i18n";
import { listed } from "../text";
import { holdsModifier } from "./modifierPicker";
import { builtWorlds, CLASS_FIXED, classFieldReason, COLONY_CLASS_FIXED } from "./planetClass";
import { depositGroups, type DepositGroup, type ModifierRow } from "./planetPage";
import { hasRingCheckbox } from "./ring";
import { distinctOps } from "./orbitLines";
import { isStar } from "./starBody";

/** A field of the selection page that some bodies take no edit of. Every body takes deposits. */
export type BodyField = "size" | "class" | "ring" | "modifiers";

type SkipKind =
  | "star"
  | "moon"
  | "asteroid"
  | "ringWorld"
  | "fixedClass"
  | "colonyClass"
  | "megastructure"
  | "noSize";

/** How a body left out is counted, and why it takes no edit of the field. */
const SKIPS: Readonly<Record<SkipKind, { count: MessageKey; why: MessageKey }>> = {
  star: { count: "edits.bodies.count.star", why: "edits.bodies.why.star" },
  moon: { count: "counts.moon", why: "edits.bodies.why.moon" },
  asteroid: { count: "counts.asteroid", why: "edits.bodies.why.asteroid" },
  ringWorld: { count: "edits.bodies.count.ring_world", why: "edits.bodies.why.ring_world" },
  fixedClass: { count: "edits.bodies.count.fixed_class", why: "edits.bodies.why.fixed_class" },
  colonyClass: { count: "edits.bodies.count.colony_class", why: "edits.bodies.why.colony_class" },
  megastructure: {
    count: "edits.bodies.count.megastructure",
    why: "edits.bodies.why.megastructure",
  },
  noSize: { count: "edits.bodies.count.no_size", why: "edits.bodies.why.no_size" },
};

/** One deposit row of a body: its type, and what a removal takes off; `null` where none can go. */
export interface SelectedDeposit {
  kind: string;
  /** What the body's source takes back to remove the deposit, and what the game takes with it. */
  removal: { ref: unknown; warnings: readonly string[] } | null;
}

/** What a body's page lists, as its document's source reads it, each row with what it gives back. */
export interface SelectedRows {
  deposits: {
    features: readonly SelectedDeposit[];
    blockers: readonly SelectedDeposit[];
    /** What the game takes away for an add of type `key`. */
    addWarnings(key: string): readonly string[];
  };
  modifiers: readonly { row: ModifierRow; ref: unknown }[];
}

/** What a body holds that its pickers read. */
export interface HeldKeys {
  /** Its deposit types, one entry per deposit. */
  deposits: readonly string[];
  /** The modifiers and planet features it has. */
  modifiers: readonly string[];
}

/** One body as its document's source reads it. */
export interface BodyReadOf {
  summary: PlanetSummary;
  rows: SelectedRows;
  held: HeldKeys;
}

/** One selected body: what its source reads of it, and what it is left out of. */
export interface SelectedBody extends BodyReadOf {
  id: number;
  name: string;
  star: boolean;
  skips: Partial<Record<BodyField, SkipKind>>;
}

/** What `selectedBody` reads besides the body. */
export interface BodyFacts {
  planetClasses: ReadonlyMap<string, PlanetClassView>;
  starClasses: ReadonlyMap<string, StarClassView>;
  /** The bodies of the system a megastructure is built at. */
  megastructures: ReadonlySet<number>;
}

function classSkip(summary: PlanetSummary, star: boolean, facts: BodyFacts): SkipKind | undefined {
  if (star) return "star";
  const reason = classFieldReason(summary.class, summary.colonised, facts.planetClasses);
  if (reason === CLASS_FIXED || builtWorlds(facts.planetClasses.get(summary.class)) !== null) {
    return "fixedClass";
  }
  if (reason === COLONY_CLASS_FIXED) {
    return "colonyClass";
  }
  if (facts.megastructures.has(summary.id)) {
    return "megastructure";
  }
  return undefined;
}

function ringSkip(summary: PlanetSummary, star: boolean, facts: BodyFacts): SkipKind | undefined {
  if (star) return "star";
  const ring = summary.ring === true;
  if (summary.moon && !ring) return "moon";
  if (
    hasRingCheckbox(
      { class: summary.class, moon: summary.moon, ring },
      facts.planetClasses,
      facts.starClasses,
    )
  ) {
    return undefined;
  }
  return facts.planetClasses.get(summary.class)?.asteroid === true ? "asteroid" : "ringWorld";
}

/** Body `read`, named `name`, as the selection page edits it. */
export function selectedBody(read: BodyReadOf, name: string, facts: BodyFacts): SelectedBody {
  const { summary } = read;
  const star = isStar(summary, facts);
  const skips: Partial<Record<BodyField, SkipKind>> = {
    size: summary.size === null ? "noSize" : undefined,
    class: classSkip(summary, star, facts),
    ring: ringSkip(summary, star, facts),
    modifiers: star ? "star" : undefined,
  };
  return { ...read, id: summary.id, name, star, skips };
}

/** The bodies that take `field`. */
export function takers(bodies: readonly SelectedBody[], field: BodyField): SelectedBody[] {
  return bodies.filter((b) => b.skips[field] === undefined);
}

/** What a field leaves out, by kind and count: "the star", "2 stars", "1 asteroid". */
function skippedKinds(bodies: readonly SelectedBody[], field: BodyField): string[] {
  const counts = new Map<SkipKind, number>();
  for (const body of bodies) {
    const skip = body.skips[field];
    if (skip !== undefined) counts.set(skip, (counts.get(skip) ?? 0) + 1);
  }
  return [...counts].map(([kind, n]) => t(SKIPS[kind].count, { n }));
}

/** The line under a field: "Skips the star and 1 asteroid.", and its hover naming each body and why. */
export interface SkipLine {
  text: string;
  title: string;
}

/** What `field` leaves out of `bodies`, or `null` when it takes every one. */
export function skipLine(bodies: readonly SelectedBody[], field: BodyField): SkipLine | null {
  const kinds = skippedKinds(bodies, field);
  if (kinds.length === 0) return null;
  const title = bodies
    .flatMap((b) => {
      const skip = b.skips[field];
      return skip === undefined ? [] : [t(SKIPS[skip].why, { name: b.name })];
    })
    .join("\n");
  return { text: t("edits.bodies.skips", { skipped: listed(kinds, "and") }), title };
}

/** "3 planets", or "3 bodies" when a star is among them. */
function bodiesNoun(bodies: readonly SelectedBody[]): MessageRef {
  return msg(bodies.some((b) => b.star) ? "counts.body" : "counts.planet", {
    n: bodies.length,
  });
}

/** The bodies an action passed over, and the message that names them and says why: "Kel, which has it". */
interface Passed {
  bodies: readonly SelectedBody[];
  why: MessageKey;
  /** What a `why` about a size or a class says they are already. */
  value?: string;
}

/** What a selection page action sends, one undo step, and the line it leaves under its section. */
export interface BodiesPlan {
  /** `null` when no body changes. */
  op: Op | null;
  note: string | null;
}

const NOTHING: BodiesPlan = { op: null, note: null };

/** The op a body's own page sends for an edit, or `null` where it changes nothing. */
export type BodyOp = (body: SelectedBody) => Op | null;

/** The op a body's own page sends to remove the row that gave back `ref`. */
export type RowOp = (body: SelectedBody, ref: unknown) => Op | null;

/** The bodies of `bodies` that `opOf` builds an op for, and those ops in the same order. */
function opsFor(
  bodies: readonly SelectedBody[],
  opOf: BodyOp,
): { sent: SelectedBody[]; ops: Op[] } {
  const sent: SelectedBody[] = [];
  const ops: Op[] = [];
  for (const body of bodies) {
    const op = opOf(body);
    if (op === null) continue;
    sent.push(body);
    ops.push(op);
  }
  return { sent, ops };
}

/**
 * The plan that sends `ops` as one edit described `${done} in ${where}`, and the note saying
 * `done` and who was skipped: those `field` leaves out and those `passed` says why it passed.
 */
function plan(
  ops: readonly Op[],
  done: MessageRef,
  where: string,
  skipped: { all: readonly SelectedBody[]; field?: BodyField; passed?: readonly Passed[] },
): BodiesPlan {
  const { all, field, passed = [] } = skipped;
  const parts = field === undefined ? [] : skippedKinds(all, field);
  for (const { bodies, why, value = "" } of passed) {
    if (bodies.length === 0) continue;
    const names = listed(
      bodies.map((b) => b.name),
      "and",
    );
    parts.push(t(why, { n: bodies.length, names, value }));
  }
  const left = listed(parts, "and");
  if (ops.length === 0) {
    return {
      op: null,
      note:
        parts.length === 0
          ? t("edits.bodies.nothing")
          : t("edits.bodies.nothing_skipped", { skipped: left }),
    };
  }
  return {
    op: { type: "Batch", description: doneIn(done, where), ops: [...ops] },
    note:
      parts.length === 0
        ? t("core.sentence", { text: done })
        : t("edits.bodies.done_skipped", { done, skipped: left }),
  };
}

function split(
  bodies: readonly SelectedBody[],
  test: (body: SelectedBody) => boolean,
): [SelectedBody[], SelectedBody[]] {
  return [bodies.filter(test), bodies.filter((b) => !test(b))];
}

/** Size `size` on every body that takes one and has another; nothing for a size under 1 or a fraction. */
export function planSize(
  bodies: readonly SelectedBody[],
  size: number,
  where: string,
  opOf: BodyOp,
): BodiesPlan {
  if (!Number.isInteger(size) || size < 1) return NOTHING;
  const [changed, same] = split(takers(bodies, "size"), (b) => b.summary.size !== size);
  const { sent, ops } = opsFor(changed, opOf);
  return plan(ops, msg("ops.set_size_of", { bodies: bodiesNoun(sent), size }), where, {
    all: bodies,
    field: "size",
    passed: [{ bodies: same, why: "edits.bodies.already", value: String(size) }],
  });
}

/** Class `key`, named `label`, on every planet that may change class and has another. */
export function planClass(
  bodies: readonly SelectedBody[],
  key: string,
  label: string,
  planetClasses: ReadonlyMap<string, PlanetClassView>,
  where: string,
  opOf: BodyOp,
): BodiesPlan {
  if (!planetClasses.has(key)) return NOTHING;
  const [differ, same] = split(takers(bodies, "class"), (b) => b.summary.class !== key);
  const [changed, unknown] = split(differ, (b) => planetClasses.has(b.summary.class));
  const { sent, ops } = opsFor(changed, opOf);
  return plan(ops, msg("ops.changed_to", { bodies: bodiesNoun(sent), to: label }), where, {
    all: bodies,
    field: "class",
    passed: [
      { bodies: same, why: "edits.bodies.already", value: label },
      { bodies: unknown, why: "edits.bodies.class_unknown" },
    ],
  });
}

/** How many of the planets that take a ring have one. */
export function ringSpread(bodies: readonly SelectedBody[]): { has: number; of: number } {
  const ringed = takers(bodies, "ring");
  return { has: ringed.filter((b) => b.summary.ring === true).length, of: ringed.length };
}

/** A ring on, or off, every planet that takes one and is not so already. */
export function planRing(
  bodies: readonly SelectedBody[],
  ring: boolean,
  where: string,
  opOf: BodyOp,
): BodiesPlan {
  const changed = takers(bodies, "ring").filter((b) => (b.summary.ring === true) !== ring);
  const { sent, ops } = opsFor(changed, opOf);
  const noun = bodiesNoun(sent);
  const done = msg(ring ? "ops.added_ring_to" : "ops.removed_ring_from", { bodies: noun });
  return plan(ops, done, where, {
    all: bodies,
    field: "ring",
  });
}

/**
 * A line kept at the orbit of every body that has one and doesn't keep one, or each kept line
 * dropped. Bodies sharing an orbit share its line, which the batch adds or takes off once.
 */
export function planKeptLine(
  bodies: readonly SelectedBody[],
  keep: boolean,
  where: string,
  opOf: BodyOp,
): BodiesPlan {
  const changed = bodies.filter((b) => (b.summary.kept_line !== null) !== keep);
  const { sent, ops } = opsFor(changed, opOf);
  const noun = bodiesNoun(sent);
  const done = msg(keep ? "ops.kept_orbit_lines" : "ops.removed_orbit_lines", { bodies: noun });
  return plan(distinctOps(ops), done, where, { all: bodies });
}

/** A deposit type found on any selected body, and the bodies that have one or more. */
export interface DepositSpread {
  group: DepositGroup;
  holders: SelectedBody[];
}

function holdsDeposit(body: SelectedBody, kind: string): boolean {
  return body.held.deposits.includes(kind);
}

/** Every deposit type on any of `bodies`, one row each in the planet page's order, and the blockers apart. */
export function depositSpread(
  bodies: readonly SelectedBody[],
  views: ReadonlyMap<string, DepositTypeView>,
): { features: DepositSpread[]; blockers: DepositSpread[] } {
  const kinds = [...new Set(bodies.flatMap((b) => b.held.deposits))];
  const { features, blockers } = depositGroups(
    kinds.map((kind, id) => ({ id, kind, swap_type: null })),
    views,
  );
  const spread = (group: DepositGroup): DepositSpread => ({
    group,
    holders: bodies.filter((b) => holdsDeposit(b, group.kind)),
  });
  return { features: features.map(spread), blockers: blockers.map(spread) };
}

/** "on 2 of 5 · Meissa I, Meissa III", or "on 5 of 5" when every one has it. */
export function spreadLine(holders: readonly SelectedBody[], of: number): string {
  const spread = { count: holders.length, total: of };
  return holders.length === of
    ? t("edits.bodies.on_of", spread)
    : t("edits.bodies.on_of_named", {
        ...spread,
        names: listed(
          holders.map((b) => b.name),
          "comma",
        ),
      });
}

/** A deposit, named `name`, on every body: a body that has one gets another. */
export function planAddDeposit(
  bodies: readonly SelectedBody[],
  name: string,
  where: string,
  opOf: BodyOp,
): BodiesPlan {
  const { sent, ops } = opsFor(bodies, opOf);
  return plan(ops, msg("ops.added_what_to", { what: name, holders: bodiesNoun(sent) }), where, {
    all: bodies,
  });
}

/** A deposit of type `kind`, named `name`, on every body that has none. */
export function planFillDeposit(
  bodies: readonly SelectedBody[],
  kind: string,
  name: string,
  where: string,
  opOf: BodyOp,
): BodiesPlan {
  return planAddDeposit(
    bodies.filter((b) => !holdsDeposit(b, kind)),
    name,
    where,
    opOf,
  );
}

/** What removing type `kind` from `body` takes off, as its own page's last row of it would. */
function depositToRemove(body: SelectedBody, kind: string) {
  const { features, blockers } = body.rows.deposits;
  const rows = [...features, ...blockers].filter((d) => d.kind === kind && d.removal !== null);
  return rows[rows.length - 1]?.removal ?? null;
}

/** One deposit of type `kind` off every body that has one, by what its row gives back. */
export function planRemoveDeposit(
  bodies: readonly SelectedBody[],
  kind: string,
  name: string,
  where: string,
  opOf: RowOp,
): BodiesPlan {
  const { sent, ops } = opsFor(bodies, (b) => {
    const removal = depositToRemove(b, kind);
    return removal === null ? null : opOf(b, removal.ref);
  });
  return plan(ops, msg("ops.removed_what_from", { what: name, holders: bodiesNoun(sent) }), where, {
    all: bodies,
  });
}

function namedWarning(body: SelectedBody, warning: string): string {
  return t("edits.bodies.named_warning", { name: body.name, warning });
}

/**
 * What removing one deposit of type `kind` from every body that has one costs their colonies,
 * as each one's own page would warn: each warning after the body's name when several have one.
 */
export function removeDepositWarnings(bodies: readonly SelectedBody[], kind: string): string[] {
  const holders = bodies.filter((b) => holdsDeposit(b, kind));
  return holders.flatMap((b) => {
    const warnings = depositToRemove(b, kind)?.warnings ?? [];
    return holders.length === 1 ? warnings : warnings.map((warning) => namedWarning(b, warning));
  });
}

/** What adding a deposit of type `kind` to every body costs their colonies, named as `removeDepositWarnings` names them. */
export function addDepositWarnings(bodies: readonly SelectedBody[], kind: string): string[] {
  return bodies.flatMap((b) => {
    const warnings = b.rows.deposits.addWarnings(kind);
    return bodies.length === 1 ? warnings : warnings.map((warning) => namedWarning(b, warning));
  });
}

/** A modifier or planet feature found on any selected planet, and the planets that have it. */
export interface ModifierSpread {
  row: ModifierRow;
  holders: SelectedBody[];
}

/** Every modifier and planet feature on any planet of `bodies` that takes modifiers, one row each. */
export function modifierSpread(bodies: readonly SelectedBody[]): ModifierSpread[] {
  const rows = new Map<string, ModifierSpread>();
  for (const body of takers(bodies, "modifiers")) {
    for (const { row } of body.rows.modifiers) {
      const spread = rows.get(row.key);
      if (spread === undefined) rows.set(row.key, { row, holders: [body] });
      else if (!spread.holders.includes(body)) spread.holders.push(body);
    }
  }
  return [...rows.values()];
}

/** A modifier, the feature that applies it and the planet flags the game sets with it, as an add takes them. */
export interface ModifierPick {
  modifier: string;
  feature: string | null;
  flags: readonly string[];
}

/** The choice of `choices` that adds row `row`. */
function choiceOf(
  row: ModifierRow,
  choices: readonly ModifierChoice[],
): ModifierChoice | undefined {
  const feature = row.feature ? row.key : null;
  return choices.find((c) => c.modifier === row.modifier && c.feature === feature);
}

/** What adding row `row` again means: its modifier, its feature when it is one, and its choice's flags. */
export function pickOf(row: ModifierRow, choices: readonly ModifierChoice[]): ModifierPick {
  return {
    modifier: row.modifier,
    feature: row.feature ? row.key : null,
    flags: choiceOf(row, choices)?.flags ?? [],
  };
}

/**
 * The planet flags removing row `row` takes off a planet with the modifiers and features `has`:
 * those its choice sets, less those another choice the planet holds sets too.
 */
export function removalFlags(
  row: ModifierRow,
  has: readonly string[],
  choices: readonly ModifierChoice[],
): string[] {
  const own = choiceOf(row, choices);
  if (own === undefined || own.flags.length === 0) return [];
  const kept = new Set(
    choices
      .filter((c) => c !== own && holdsModifier(has, c.modifier, c.feature))
      .flatMap((c) => c.flags),
  );
  return own.flags.filter((flag) => !kept.has(flag));
}

/** `pick`, named `name`, on every planet that takes modifiers and has not got it. */
export function planAddModifier(
  bodies: readonly SelectedBody[],
  pick: ModifierPick,
  name: string,
  where: string,
  opOf: BodyOp,
): BodiesPlan {
  const [has, lacking] = split(takers(bodies, "modifiers"), (b) =>
    holdsModifier(b.held.modifiers, pick.modifier, pick.feature),
  );
  const { sent, ops } = opsFor(lacking, opOf);
  return plan(ops, msg("ops.added_what_to", { what: name, holders: bodiesNoun(sent) }), where, {
    all: bodies,
    field: "modifiers",
    passed: [{ bodies: has, why: "edits.bodies.has_it" }],
  });
}

/** The modifier or feature row `key`, named `name`, off every planet that has it, by what its row gives back. */
export function planRemoveModifier(
  bodies: readonly SelectedBody[],
  key: string,
  name: string,
  where: string,
  opOf: RowOp,
): BodiesPlan {
  const { sent, ops } = opsFor(takers(bodies, "modifiers"), (b) => {
    const held = b.rows.modifiers.find(({ row }) => row.key === key);
    return held === undefined ? null : opOf(b, held.ref);
  });
  return plan(ops, msg("ops.removed_what_from", { what: name, holders: bodiesNoun(sent) }), where, {
    all: bodies,
  });
}
