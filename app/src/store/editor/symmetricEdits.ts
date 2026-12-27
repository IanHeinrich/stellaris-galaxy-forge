/** Single edits under the global symmetry: each op widened to every copy, as one edit. */
import type { LanePair } from "../../generated/LanePair";
import type { NewSystem } from "../../generated/NewSystem";
import type { Op } from "../../generated/Op";
import type { SpawnScript } from "../../generated/SpawnScript";
import type { SystemMove } from "../../generated/SystemMove";
import type { SystemNode } from "../../generated/SystemNode";
import { pairOf, PairMap, type Pair } from "../../lib/geometry/pairs";
import { orbitsOf, type Orbit } from "../../lib/geometry/orbits";
import { copies, counterpartAt, imageOf, type Symmetry } from "../../lib/geometry/symmetry";
import { enabledScriptFor, nextSystemId } from "../../lib/scenario/paint";
import { symmetricCopies } from "../../lib/placement/symmetricCopies";
import { initializersOp, spawnScriptsOp, spawnWeightsOp } from "../../lib/systemsBatch";
import { msg, type MessageKey, type MessageRef } from "../../lib/i18n/index";
import { isPrevented, linked, systemLabelOf, useGalaxyStore } from "../galaxyStore";
import { useToolStore } from "../toolStore";

function symmetry(): Symmetry {
  return useToolStore.getState().symmetry;
}

/** The system at image `k` of system `id`, which may be `id` itself; null where there is none. */
function imageId(id: number, k: number): number | null {
  const { systems, grid } = useGalaxyStore.getState();
  const s = systems.get(id);
  return s && grid ? counterpartAt(grid, s, symmetry(), k) : null;
}

/** `ids` and every counterpart of them, each once, `ids` first. */
export function symmetricIds(ids: readonly number[]): number[] {
  const out = new Set(ids);
  const n = copies(symmetry());
  for (const id of ids) {
    for (let k = 1; k < n; k++) {
      const c = imageId(id, k);
      if (c !== null) out.add(c);
    }
  }
  return [...out];
}

/** At how many places the symmetry repeats one of `ids` there is no system to change with it. */
export function unmatchedPlaces(ids: readonly number[]): number {
  const n = copies(symmetry());
  // A system on a mirror's axis or at the centre is its own image, so it has fewer places.
  return movePlan(ids).orbits.reduce(
    (sum, { fixedBy, members }) =>
      sum + Math.max(0, Math.round(n / fixedBy.length) - members.length),
    0,
  );
}

/** Which systems a move carries, and by which image of whose displacement. */
export interface MovePlan {
  readonly symmetry: Symmetry;
  readonly orbits: readonly Orbit[];
}

/**
 * The systems in `ids` grouped with their counterparts, one orbit each. An orbit is led by the
 * first of its systems in `ids`, and every member takes its own copy's image of the lead's move.
 */
export function movePlan(ids: readonly number[]): MovePlan {
  const sym = symmetry();
  const { systems, grid } = useGalaxyStore.getState();
  return { symmetry: sym, orbits: orbitsOf(ids, systems, grid, sym) };
}

/** Every system `plan` carries, each moved by its copy's image of its lead's move in `moves`. */
export function plannedMoves(plan: MovePlan, moves: readonly SystemMove[]): SystemMove[] {
  const byId = new Map(moves.map((m) => [m.system, m]));
  return plan.orbits.flatMap(({ lead, members }) => {
    const to = byId.get(lead.id);
    if (!to) return [];
    const d = { x: to.x - lead.x, y: to.y - lead.y };
    return members.map((m) => {
      if (m === lead) return { system: m.id, x: to.x, y: to.y };
      const e = imageOf(d, plan.symmetry, m.k);
      return { system: m.id, x: m.x + e.x, y: m.y + e.y };
    });
  });
}

/** `lanes` and each one's images between the ends' counterparts that `wanted` takes, each once. */
function counterpartLanes(
  lanes: readonly LanePair[],
  wanted: (a: number, b: number) => boolean,
): LanePair[] {
  const out = new PairMap<LanePair>();
  for (const l of lanes) out.set(l.a, l.b, l);
  for (const l of lanes) {
    for (let k = 1; k < copies(symmetry()); k++) {
      const a = imageId(l.a, k);
      const b = imageId(l.b, k);
      if (a === null || b === null || a === b || out.has(a, b) || !wanted(a, b)) continue;
      out.set(a, b, { a, b, bridge: l.bridge });
    }
  }
  return [...out.values()];
}

function joined(a: number, b: number): boolean {
  return linked(useGalaxyStore.getState().systems, a, b);
}

function barred(a: number, b: number): boolean {
  return isPrevented(useGalaxyStore.getState().systems, a, b);
}

/**
 * `entries` and, for every counterpart of their systems not already among them, the value
 * `counterpartValue` gives it, if any.
 */
function symmetricEntries<T>(
  entries: ReadonlyArray<readonly [number, T]>,
  counterpartValue: (value: T, counterpart: SystemNode) => T | undefined = (value) => value,
): Array<[number, T]> {
  const all = useGalaxyStore.getState().systems;
  const out = new Map<number, T>(entries);
  for (const [id, value] of entries) {
    for (const c of symmetricIds([id])) {
      const counterpart = all.get(c);
      if (out.has(c) || !counterpart) continue;
      const v = counterpartValue(value, counterpart);
      if (v !== undefined) out.set(c, v);
    }
  }
  return [...out];
}

/** A seat only one system can hold, Sol or one reserved for an empire: it stays where it was set. */
function reservedSeat(script: SpawnScript | null): boolean {
  const kind = script?.paint_a_galaxy.kind;
  return kind === "sol" || typeof kind === "object";
}

/** `script`'s seat on a counterpart, with the counterpart's own random value. */
function sameSeat(
  script: SpawnScript | null,
  counterpart: SystemNode,
): SpawnScript | null | undefined {
  if (script === null) return null;
  if (reservedSeat(script)) return undefined;
  const own = counterpart.spawn_script?.paint_a_galaxy.random_value ?? counterpart.id % 10;
  return { paint_a_galaxy: { ...script.paint_a_galaxy, random_value: own } };
}

const initializers = (all: Array<[number, string | null]>): Op => initializersOp(all);
const weights = (all: Array<[number, number | null]>): Op => spawnWeightsOp(all);
const scripts = (all: Array<[number, SpawnScript | null]>): Op => spawnScriptsOp(all);

/** `op` widened alone, or as one Batch named `description` when symmetry adds to it. */
function widened(op: Op, grew: boolean, wide: Op, description: MessageRef): Op {
  if (!grew) return op;
  return { type: "Batch", description, ops: wide.type === "Batch" ? wide.ops : [wide] };
}

function addSystems(op: Extract<Op, { type: "AddSystem" }>): Op {
  const { systems: all, grid } = useGalaxyStore.getState();
  const kept = symmetricCopies([op], symmetry(), grid ?? undefined).points;
  if (kept.length === 1) return op;
  const first = op.system ?? nextSystemId(all.values());
  const { name, initializer, spawn_weight, spawn_script } = op;
  const systems = kept.map((p, i): NewSystem => ({
    system: first + i,
    x: p.x,
    y: p.y,
    name,
    initializer,
    spawn_weight,
    spawn_script: i === 0 || spawn_script === null ? spawn_script : enabledScriptFor(first + i),
  }));
  return {
    type: "Batch",
    description: msg("ops.added", { what: systems_(systems.length) }),
    ops: [{ type: "AddSystems", systems }],
  };
}

export type MoveOp = Extract<Op, { type: "MoveSystem" | "MoveSystems" }>;

function movesOf(op: MoveOp): SystemMove[] {
  return op.type === "MoveSystem" ? [{ system: op.system, x: op.x, y: op.y }] : op.moves;
}

/** The ids `op` moves, in its order: the first of each orbit leads it. */
export function movedIds(op: MoveOp): number[] {
  return movesOf(op).map((m) => m.system);
}

/** `op` with the moves `plan` makes of it, as one Batch when that carries more systems. */
export function plannedMoveOp(plan: MovePlan, op: MoveOp): Op {
  const moves = movesOf(op);
  const all = plannedMoves(plan, moves);
  const wide: Op = { type: "MoveSystems", moves: all };
  if (all.length > moves.length) {
    return widened(op, true, wide, msg("ops.moved", { what: systems_(all.length) }));
  }
  return op.type === "MoveSystem" ? op : wide;
}

function addLanes(op: Op, lanes: readonly LanePair[]): Op {
  const all = counterpartLanes(lanes, (a, b) => !joined(a, b) && !barred(a, b));
  const wide: Op = { type: "AddLanePairs", lanes: all };
  return widened(
    op,
    all.length > lanes.length,
    wide,
    msg("ops.added", { what: lanes_(all.length) }),
  );
}

function cutLanes(op: Op, pairs: readonly Pair[]): Op {
  const lanes = pairs.map(([a, b]) => ({ a, b, bridge: false }));
  const all = counterpartLanes(lanes, joined).map(({ a, b }) => pairOf(a, b));
  const wide: Op = { type: "RemoveLanePairs", lanes: all };
  return widened(
    op,
    all.length > pairs.length,
    wide,
    msg("ops.cut", { lanes: lanes_(all.length) }),
  );
}

/** `pairs` and each one's images between the ends' counterparts that `wanted` takes, each once. */
function counterpartPairs(
  pairs: readonly Pair[],
  wanted: (a: number, b: number) => boolean,
): Pair[] {
  const lanes = pairs.map(([a, b]) => ({ a, b, bridge: false }));
  return counterpartLanes(lanes, wanted).map(({ a, b }): Pair => [a, b]);
}

/** `ops` as one edit named `description`: the op itself when there is one, null when none. */
function oneEdit(ops: Op[], description: MessageRef): Op | null {
  if (ops.length <= 1) return ops[0] ?? null;
  return { type: "Batch", description, ops };
}

/**
 * Prevents a lane between each of `pairs` and, under the global symmetry, each counterpart pair
 * not prevented yet, as one edit; null when there is nothing to do. With `cutting` a lane
 * standing between any of them is cut first, even where the pair is already prevented. Without
 * it a pair joined by a lane is left out, as the core refuses to prevent it.
 */
export function preventOp(pairs: readonly Pair[], cutting: boolean): Op | null {
  const cuts = (a: number, b: number) => cutting && joined(a, b);
  const prevents = (a: number, b: number) => !barred(a, b) && (cutting || !joined(a, b));
  const wanted = (a: number, b: number) => cuts(a, b) || prevents(a, b);
  const all = counterpartPairs(pairs, wanted).filter(([a, b]) => wanted(a, b));
  const cut = all.filter(([a, b]) => cuts(a, b));
  const prevent = all.filter(([a, b]) => prevents(a, b));
  const ops: Op[] = [];
  if (cut.length === 1) ops.push({ type: "RemoveLane", a: cut[0][0], b: cut[0][1] });
  else if (cut.length > 1) ops.push({ type: "RemoveLanePairs", lanes: cut });
  for (const [a, b] of prevent) ops.push({ type: "PreventLane", a, b });
  return oneEdit(ops, preventDescription(prevent, cut.length));
}

function preventDescription(prevent: readonly Pair[], cut: number): MessageRef {
  if (cut === 0) return msg("ops.prevented_lanes", { lanes: lanes_(prevent.length) });
  if (prevent.length === 0) return msg("ops.cut", { lanes: lanes_(cut) });
  if (prevent.length === 1 && cut === 1) {
    const [a, b] = prevent[0];
    return msg("ops.cut_and_prevented_lane", { a: systemLabelOf(a), b: systemLabelOf(b) });
  }
  return msg("ops.cut_and_prevented_lanes", {
    cut: lanes_(cut),
    prevented: lanes_(prevent.length),
  });
}

/** `n` systems, as a description counts them. */
function systems_(n: number): MessageRef {
  return msg("counts.system", { n });
}

/** `n` lanes, as a description counts them. */
function lanes_(n: number): MessageRef {
  return msg("counts.lane", { n });
}

/**
 * Allows a lane again between each of `pairs` and, under the global symmetry, each counterpart
 * pair the scenario prevents, as one edit; null for no pairs.
 */
export function allowOp(pairs: readonly Pair[]): Op | null {
  const all = counterpartPairs(pairs, barred).filter(([a, b]) => barred(a, b));
  const ops = all.map(([a, b]): Op => ({ type: "AllowLane", a, b }));
  return oneEdit(ops, msg("ops.allowed_lanes", { lanes: lanes_(all.length) }));
}

function isolate(op: Op, ids: readonly number[]): Op {
  const asked = new Set(ids);
  const all = symmetricIds(ids).filter(
    (id) => asked.has(id) || (useGalaxyStore.getState().systems.get(id)?.lanes.length ?? 0) > 0,
  );
  const wide: Op = { type: "IsolateSystems", systems: all };
  return widened(
    op,
    all.length > ids.length,
    wide,
    msg("ops.isolated", { what: systems_(all.length) }),
  );
}

function remove(op: Op, ids: readonly number[]): Op {
  const all = symmetricIds(ids);
  const wide: Op = { type: "RemoveSystems", systems: all };
  return widened(
    op,
    all.length > ids.length,
    wide,
    msg("ops.deleted", { what: systems_(all.length) }),
  );
}

function entriesOp<T>(
  op: Op,
  entries: ReadonlyArray<readonly [number, T]>,
  build: (all: Array<[number, T]>) => Op,
  key: MessageKey,
  counterpartValue?: (value: T, counterpart: SystemNode) => T | undefined,
): Op {
  const all = symmetricEntries(entries, counterpartValue);
  return widened(op, all.length > entries.length, build(all), msg(key, { n: all.length }));
}

interface Widen<T extends Op["type"]> {
  /** The systems the op changes; none for one that only adds. */
  systems(op: Extract<Op, { type: T }>): number[];
  wide(op: Extract<Op, { type: T }>): Op;
}

/** The ends of `lanes`. */
function endsOf(lanes: readonly LanePair[]): number[] {
  return lanes.flatMap(({ a, b }) => [a, b]);
}

/**
 * How the global symmetry widens each kind of op: adding, moving, deleting or isolating
 * systems, adding, cutting, preventing or allowing lanes and setting an initializer or spawn
 * reach every counterpart too, the system at each image of the one edited. Null for an op
 * symmetry leaves as it is.
 */
const WIDEN: { [T in Op["type"]]: Widen<T> | null } = {
  AddSystem: { systems: () => [], wide: addSystems },
  MoveSystem: { systems: movedIds, wide: (op) => plannedMoveOp(movePlan(movedIds(op)), op) },
  MoveSystems: { systems: movedIds, wide: (op) => plannedMoveOp(movePlan(movedIds(op)), op) },
  SwapSystems: null,
  AddLane: {
    systems: ({ a, b }) => [a, b],
    wide: (op) => addLanes(op, [{ a: op.a, b: op.b, bridge: op.bridge }]),
  },
  AddLanes: {
    systems: ({ from, to }) => [from, ...to.map(([id]) => id)],
    wide: (op) =>
      addLanes(
        op,
        op.to.map(([to, bridge]) => ({ a: op.from, b: to, bridge })),
      ),
  },
  AddLanePairs: { systems: ({ lanes }) => endsOf(lanes), wide: (op) => addLanes(op, op.lanes) },
  RemoveLane: { systems: ({ a, b }) => [a, b], wide: (op) => cutLanes(op, [[op.a, op.b]]) },
  RemoveLanes: {
    systems: ({ from, to }) => [from, ...to],
    wide: (op) =>
      cutLanes(
        op,
        op.to.map((to): Pair => [op.from, to]),
      ),
  },
  RemoveLanePairs: { systems: ({ lanes }) => lanes.flat(), wide: (op) => cutLanes(op, op.lanes) },
  IsolateSystem: { systems: ({ system }) => [system], wide: (op) => isolate(op, [op.system]) },
  IsolateSystems: { systems: ({ systems }) => systems, wide: (op) => isolate(op, op.systems) },
  RemoveSystem: { systems: ({ system }) => [system], wide: (op) => remove(op, [op.system]) },
  RemoveSystems: { systems: ({ systems }) => systems, wide: (op) => remove(op, op.systems) },
  DeleteSystem: null,
  SetSystemOwner: null,
  SetInitializer: {
    systems: ({ system }) => [system],
    wide: (op) =>
      entriesOp(op, [[op.system, op.initializer]], initializers, "ops.set_initializer_of"),
  },
  SetSpawnWeight: {
    systems: ({ system }) => [system],
    wide: (op) => entriesOp(op, [[op.system, op.base]], weights, "ops.set_spawn_weights"),
  },
  SetSpawnScript: {
    systems: ({ system }) => [system],
    wide: (op) => entriesOp(op, [[op.system, op.script]], scripts, "ops.set_seat_of", sameSeat),
  },
  NormaliseLaneLength: null,
  NormaliseLaneLengths: null,
  MoveNebula: null,
  RotateSystems: null,
  AddNebula: null,
  RemoveNebula: null,
  SetNebulaRadius: null,
  RenameNebula: null,
  AddSystems: null,
  SetHeaderField: null,
  SetHeaderKeys: null,
  SetHeaderList: null,
  SetFeZone: null,
  SetWormholePair: null,
  SetWormholeEnds: null,
  SetFeLinks: null,
  SetFeLinkFlags: null,
  SetHomeSystem: null,
  PreventLane: {
    systems: ({ a, b }) => [a, b],
    wide: (op) => preventOp([[op.a, op.b]], false) ?? op,
  },
  AllowLane: { systems: ({ a, b }) => [a, b], wide: (op) => allowOp([[op.a, op.b]]) ?? op },
  SetLGateOutcome: null,
  SetGalaxySetting: null,
  SetDate: null,
  AddFlag: null,
  RemoveFlag: null,
  AddPrecursor: null,
  RemovePrecursor: null,
  SetStarClass: null,
  SetBodySize: null,
  AddBodyModifier: null,
  RemoveBodyModifier: null,
  AddAnomaly: null,
  RemoveAnomaly: null,
  SetSurveyed: null,
  SetSurveyedBodies: null,
  AddVisitedSystem: null,
  AddVisitedSystems: null,
  AddDigSite: null,
  RemoveDigSite: null,
  AddEventTarget: null,
  SetEmpireMapColors: null,
  SetEmpireFlag: null,
  RenameEmpire: null,
  SetStoredResource: null,
  SetLeaderLevel: null,
  SetLeaderAge: null,
  RenameLeader: null,
  SetEmpireEthics: null,
  AddCivic: null,
  RemoveCivic: null,
  AddLeaderTrait: null,
  RemoveLeaderTrait: null,
  AddSpeciesTrait: null,
  RemoveSpeciesTrait: null,
  RecruitLeader: null,
  AddLeader: null,
  AddParagon: null,
  AddGray: null,
  RemoveLeader: null,
  SetLeaderEmpire: null,
  AddSystemFromSpec: null,
  AddDeposit: null,
  RemoveDeposit: null,
  AddOrbitalLine: null,
  RemoveOrbitalLine: null,
  ReplaceSystemFromSpec: null,
  RenameSystem: null,
  SetNebulaTurbulent: null,
  MoveBody: null,
  SetBodyParent: null,
  MoveWormhole: null,
  AddWormholePair: null,
  RemoveWormholePair: null,
  SetBodyRing: null,
  SetBodyModel: null,
  SetBodyLandscape: null,
  SetBodyClass: null,
  AddBelt: null,
  RemoveBelt: null,
  SetBeltRadius: null,
  SetBeltKind: null,
  SetInnerRadius: null,
  SetSystemHeights: null,
  MoveBodyToSystem: null,
  MoveFleet: null,
  DeleteFleet: null,
  RenameBody: null,
  RemoveColony: null,
  SetPreFtlAge: null,
  DeletePreFtl: null,
  DeleteBody: null,
  AddBody: null,
  AddHabitat: null,
  AddRingWorld: null,
  AddMegastructure: null,
  RemoveMegastructure: null,
  MoveMegastructure: null,
  DeleteMegastructure: null,
  SetMegastructureType: null,
  DeleteRingWorld: null,
  AddAmbientObject: null,
  MoveAmbientObject: null,
  RemoveAmbientObject: null,
  AddSystemModifier: null,
  RemoveSystemModifier: null,
  Batch: { systems: ({ ops }) => ops.flatMap(systemsOf), wide: widenBatch },
};

/**
 * A batch of one entry op per system, initializers, weights or seats, widened as the op for
 * one system is: one member per system, a counterpart the batch already sets keeping its own
 * value. Any other batch is left as it is.
 */
function widenBatch(op: Extract<Op, { type: "Batch" }>): Op {
  const members = <T extends Op["type"]>(type: T) =>
    op.ops.every((m) => m.type === type) ? (op.ops as Array<Extract<Op, { type: T }>>) : null;
  const initializerOps = members("SetInitializer");
  if (initializerOps) {
    const entries = initializerOps.map((m) => [m.system, m.initializer] as const);
    return entriesOp(op, entries, initializers, "ops.set_initializer_of");
  }
  const weightOps = members("SetSpawnWeight");
  if (weightOps) {
    const entries = weightOps.map((m) => [m.system, m.base] as const);
    return entriesOp(op, entries, weights, "ops.set_spawn_weights");
  }
  const scriptOps = members("SetSpawnScript");
  if (scriptOps) {
    const entries = scriptOps.map((m) => [m.system, m.script] as const);
    return entriesOp(op, entries, scripts, "ops.set_seat_of", sameSeat);
  }
  return op;
}

/** `op` as the global symmetry makes it; an op symmetry adds nothing to is returned as it is. */
export function symmetricOp(op: Op): Op {
  const widen = widening(op);
  return widen && copies(symmetry()) > 1 ? widen.wide(op) : op;
}

function widening(op: Op): Widen<Op["type"]> | null {
  return WIDEN[op.type] as Widen<Op["type"]> | null;
}

/** The systems `op` changes, of an op symmetry widens; none for any other. */
export function systemsOf(op: Op): number[] {
  return widening(op)?.systems(op) ?? [];
}

/**
 * The seat `seat` makes of `system` and, under the global symmetry, the one it makes of each
 * counterpart, as one edit; null when it makes none of `system`. `seat` leaves a system it
 * returns undefined for as it is, and a seat reserved for one empire is set on `system` alone.
 */
export function symmetricSeat(
  system: SystemNode,
  seat: (system: SystemNode) => SpawnScript | null | undefined,
): Op | null {
  const script = seat(system);
  if (script === undefined) return null;
  const op: Op = { type: "SetSpawnScript", system: system.id, script };
  if (copies(symmetry()) === 1 || reservedSeat(script)) return op;
  return entriesOp(op, [[system.id, script]], scripts, "ops.set_seat_of", (_, counterpart) =>
    seat(counterpart),
  );
}
