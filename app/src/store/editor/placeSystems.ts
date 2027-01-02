import type { RandomSystems } from "../../api/addSystem";
import type { LaneEnd } from "../../generated/LaneEnd";
import type { NewSystem } from "../../generated/NewSystem";
import type { Op } from "../../generated/Op";
import type { SystemPick } from "../../generated/SystemPick";
import type { Pair } from "../../lib/geometry/pairs";
import type { Pt } from "../../lib/geometry/pt";
import { provisionalIndex } from "../../lib/placement/lanes";
import type { Placement } from "../../lib/placement/placement";
import { nextSystemId } from "../../lib/scenario/paint";
import type { Arrangement } from "../../lib/shapes/types";
import { msg, type MessageKey, type MessageRef } from "../../lib/i18n/index";
import { systems } from "./editorEdits";

/** `lead`, given the systems a placement adds, and its lanes: "Painted 3 systems and 2 lanes". */
export function placeDescription(
  lead: MessageRef,
  points: readonly Pt[],
  pairs: readonly Pair[],
): MessageRef {
  const placed = msg(lead.key as MessageKey, {
    ...lead.args,
    systems: msg("counts.system", { n: points.length }),
  });
  if (pairs.length === 0) return placed;
  return msg("ops.and_lanes", { edit: placed, lanes: msg("counts.lane", { n: pairs.length }) });
}

/**
 * The placement's systems and lanes as one Batch, described by `placeDescription`. It numbers
 * the new systems from the galaxy as it is, so build it inside `runEdit`.
 */
export function placeSystems({ points, pairs }: Placement, lead: MessageRef): Op {
  const first = nextSystemId(systems().values());
  const real = (id: number) => (id < 0 ? first + provisionalIndex(id) : id);
  const ops: Op[] = [
    { type: "AddSystems", systems: points.map((p, i) => newSystem(first + i, p)) },
  ];
  if (pairs.length > 0) {
    ops.push({
      type: "AddLanePairs",
      lanes: pairs.map(([a, b]) => ({ a: real(a), b: real(b), bridge: false })),
    });
  }
  return { type: "Batch", description: placeDescription(lead, points, pairs), ops };
}

/**
 * An arrangement as one Batch named `description`: the lanes between selected systems it takes
 * out, the moves, then the lanes it lays, so each new lane is measured where its ends now are.
 */
export function arrangeSystems({ moves, cut, added }: Arrangement, description: MessageRef): Op {
  const ops: Op[] = [];
  if (cut.length > 0) ops.push({ type: "RemoveLanePairs", lanes: [...cut] });
  ops.push({ type: "MoveSystems", moves: [...moves] });
  if (added.length > 0) {
    ops.push({ type: "AddLanePairs", lanes: added.map(([a, b]) => ({ a, b, bridge: false })) });
  }
  return { type: "Batch", description, ops };
}

/** A lane end of a placement: a new point by its index, or a system the galaxy holds. */
function laneEnd(id: number): LaneEnd {
  return id < 0 ? { kind: "new", index: provisionalIndex(id) } : { kind: "held", system: id };
}

/**
 * What rolling a placement's systems into a save sends: each point with what `pickOf` its index
 * says it is built from, and its lanes, a new point's end by its index.
 */
export function rolledArgs(
  { points, pairs }: Placement,
  pickOf: (index: number) => SystemPick,
  seed: number,
  description: MessageRef,
): RandomSystems {
  return {
    seed,
    systems: points.map((p, i) => ({ x: p.x, y: p.y, pick: pickOf(i) })),
    lanes: pairs.map(([a, b]) => [laneEnd(a), laneEnd(b)]),
    description,
  };
}

function newSystem(id: number, p: Pt): NewSystem {
  return {
    system: id,
    x: p.x,
    y: p.y,
    name: null,
    initializer: null,
    spawn_weight: null,
    spawn_script: null,
  };
}
