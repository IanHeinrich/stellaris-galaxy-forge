import type { NewSystem } from "../../generated/NewSystem";
import type { Op } from "../../generated/Op";
import { msg } from "../../lib/i18n/index";
import { nextSystemId } from "../../lib/scenario/paint";
import { specialLinksNow } from "../galaxy/specialLinks";
import { systems } from "./editorEdits";
import { placeDescription } from "./placeSystems";
import { symmetricOp } from "./symmetricEdits";

type AddSystem = Extract<Op, { type: "AddSystem" }>;

/**
 * `op` under the global symmetry and, with `join`, the lanes from each system it adds to the ones
 * near it, as one edit. It numbers the new systems from the galaxy as it is, so build it inside
 * `runEdit`.
 */
export function joinedOp(op: AddSystem, join: boolean): Op {
  const wide = symmetricOp(op);
  if (!join) return wide;
  const added = addedBy(wide, nextSystemId(systems().values()));
  const places = added.map(({ x, y }) => ({ x, y, star_class: null, refused: null }));
  const links = specialLinksNow({ places, lanes: [] });
  if (links.length === 0) return wide;
  const lanes = links.map(([index, b]) => ({ a: added[index].system, b, bridge: false }));
  return {
    type: "Batch",
    description: placeDescription(
      msg("ops.added", { what: msg("counts.system", { n: added.length }) }),
      added,
      lanes.map(({ a, b }) => [a, b]),
    ),
    ops: [
      { type: "AddSystems", systems: added },
      { type: "AddLanePairs", lanes },
    ],
  };
}

/** The systems `op` adds, the first numbered `first` where it names none. */
function addedBy(op: Op, first: number): NewSystem[] {
  if (op.type === "AddSystems") return op.systems;
  if (op.type === "Batch") return op.ops.flatMap((part) => addedBy(part, first));
  if (op.type !== "AddSystem") return [];
  const { x, y, name, initializer, spawn_weight, spawn_script } = op;
  return [{ system: op.system ?? first, x, y, name, initializer, spawn_weight, spawn_script }];
}
