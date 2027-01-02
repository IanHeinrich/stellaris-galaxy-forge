/** Which kinds of op the global symmetry widens, and how. */
import type { LanePair } from "../../generated/LanePair";
import type { Op } from "../../generated/Op";
import type { Pair } from "../../lib/geometry/pairs";
import { copies } from "../../lib/geometry/symmetry";
import { useToolStore } from "../toolStore";
import {
  addLanes,
  addSystems,
  allowOp,
  cutLanes,
  entriesOp,
  initializers,
  isolate,
  movedIds,
  movePlan,
  plannedMoveOp,
  preventOp,
  remove,
  sameInitializer,
  sameSeat,
  scripts,
  weights,
} from "./symmetricEdits";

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
      entriesOp(
        op,
        [[op.system, op.initializer]],
        initializers,
        "ops.set_initializer_of",
        sameInitializer,
      ),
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
  SetTechnologies: null,
  SetCurrentResearch: null,
  SetStoredResearch: null,
  SetTechnologyOnOffer: null,
  AddRelic: null,
  RemoveRelic: null,
  MoveRelic: null,
  RemoveTruce: null,
  SetOverlord: null,
  DeleteWar: null,
  RemoveFromWar: null,
  AddToFederation: null,
  RemoveFromFederation: null,
  SetFederationPresident: null,
  AddWarInHeaven: null,
  SetLeaderLevel: null,
  SetLeaderAge: null,
  SetLeaderTier: null,
  SetLeaderImmortal: null,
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
    return entriesOp(op, entries, initializers, "ops.set_initializer_of", sameInitializer);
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
  return widen && copies(useToolStore.getState().symmetry) > 1 ? widen.wide(op) : op;
}

function widening(op: Op): Widen<Op["type"]> | null {
  return WIDEN[op.type] as Widen<Op["type"]> | null;
}

/** The systems `op` changes, of an op symmetry widens; none for any other. */
export function systemsOf(op: Op): number[] {
  return widening(op)?.systems(op) ?? [];
}
