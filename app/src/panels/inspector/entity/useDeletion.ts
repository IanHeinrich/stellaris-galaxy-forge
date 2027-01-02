import type { DocumentKind } from "../../../generated/DocumentKind";
import type { LeaderView } from "../../../generated/LeaderView";
import type { MegastructureView } from "../../../generated/MegastructureView";
import type { Op } from "../../../generated/Op";
import { DELETE_AMBIENT_OBJECT } from "../../../lib/megastructures/ambientObjectAdd";
import { msg, t } from "../../../lib/i18n";
import { removeAmbientObjectOp } from "../../../lib/megastructures/ambientObjects";
import { DELETE_FLEET, deleteFleetOp, deleteFleetsOp } from "../../../lib/details/fleetMoves";
import {
  deleteMegastructureOp,
  DELETE_MEGASTRUCTURE,
  removeRuinOp,
} from "../../../lib/megastructures/megastructureRemoval";
import {
  deleteLabel,
  deleteOp,
  REMOVE_COLONY,
  removeColonyOp,
  type DeletedBody,
} from "../../../lib/details/planetRemoval";
import { REMOVE_CIVILISATION, removeCivilisationOp } from "../../../lib/empires/preFtl";
import {
  DELETE_RING_WORLD,
  deleteRingWorldOp,
  isRingRow,
  isRingSegment,
} from "../../../lib/megastructures/ringWorldRemoval";
import { DELETE_SYSTEM, deleteSystemOp } from "../../../lib/details/systemRemoval";
import { DISMISS_LEADER, dismissLeaderOp } from "../../../lib/leaders/leaderRoster";
import { useFileSessionStore } from "../../../store/fileSessionStore";
import { deleteFleet, deleteFleets } from "../../../store/fleetEdits";
import { useGameDataStore } from "../../../store/gameDataStore";
import { useT } from "../../../store/app/languageStore";
import { dismissLeader } from "../../../store/leaders/leaderDismissal";
import {
  deleteMegastructure,
  removeRuin,
} from "../../../store/megastructures/megastructureRemoval";
import { removeAmbientObject } from "../../../store/megastructures/placedRemoval";
import { planetEditAdapterFor } from "../../../store/bodies/planetEditAdapter";
import { removeCivilisation } from "../../../store/empires/preFtlEdits";
import { removeSystems } from "../../../store/editor/removalEdits";
import { deleteRingWorld } from "../../../store/megastructures/ringWorldRemoval";
import { useOpCheck } from "../../useOpCheck";

/**
 * What a page or a menu deletes, named `name`: a body of `system` with its class, the colony on a body, a pre-FTL civilisation whose homeworld is in `system`, a megastructure whose `row` is its type key and whose system is null where no system
 * read so far lists it, a ruin or an ambient object a scenario system's own block places, a leader of a country named `empire`, a fleet, several fleets of one system, or a system a save already had.
 */
export type DeletionTarget =
  | { kind: "planet"; system: number; id: number; name: string; body: DeletedBody; class: string }
  | { kind: "colony"; system: number; id: number; name: string }
  | { kind: "civilisation"; system: number | null; country: number; name: string }
  | { kind: "megastructure"; system: number | null; id: number; name: string; row: string }
  | { kind: "ruin"; system: number; id: number; name: string }
  | { kind: "ambientObject"; system: number; id: number; name: string }
  | { kind: "fleet"; system: number | null; id: number; name: string }
  | { kind: "fleets"; system: number; ids: readonly number[] }
  | { kind: "leader"; leader: LeaderView; empire: string }
  | { kind: "system"; system: number; id: number; name: string };

type Kind = DeletionTarget["kind"];

/** What the table reads besides the target: the document's kind and the install's megastructure types. */
interface Setting {
  documentKind: DocumentKind | null;
  types: ReadonlyMap<string, MegastructureView>;
}

interface Deletion {
  label: string;
  /** The op whose refusal the core is asked for. */
  op: Op;
  run: () => Promise<boolean>;
}

function ringWorld(system: number): Deletion {
  return {
    label: t(DELETE_RING_WORLD),
    op: deleteRingWorldOp(system),
    run: () => deleteRingWorld(system),
  };
}

/** Each kind's deletion; a ring world segment and a ring world row delete their whole ring. */
const DELETIONS: {
  [K in Kind]: (target: Extract<DeletionTarget, { kind: K }>, setting: Setting) => Deletion;
} = {
  planet: (target, { documentKind }) =>
    isRingSegment(target.class)
      ? ringWorld(target.system)
      : {
          label: deleteLabel(target.body),
          op: deleteOp(target.id),
          run: () =>
            planetEditAdapterFor(documentKind, { system: target.system, id: target.id }).remove(
              target.name,
              target.body === "moon",
            ),
        },
  colony: (target, { documentKind }) => ({
    label: t(REMOVE_COLONY),
    op: removeColonyOp(target.id),
    run: () =>
      planetEditAdapterFor(documentKind, { system: target.system, id: target.id }).removeColony(
        target.name,
      ),
  }),
  civilisation: (target) => ({
    label: t(REMOVE_CIVILISATION),
    op: removeCivilisationOp(target.country),
    run: () => removeCivilisation(target.country, target.name),
  }),
  megastructure: (target, { types }) =>
    target.system !== null && isRingRow(target.row, types)
      ? ringWorld(target.system)
      : {
          label: t(DELETE_MEGASTRUCTURE),
          op: deleteMegastructureOp(target.id),
          run: () => deleteMegastructure(target.id, target.name, target.system),
        },
  ruin: (target) => ({
    label: t(DELETE_MEGASTRUCTURE),
    op: removeRuinOp(target.id),
    run: () => removeRuin(target.id, target.name, target.system),
  }),
  ambientObject: (target) => ({
    label: t(DELETE_AMBIENT_OBJECT),
    op: removeAmbientObjectOp(target.id),
    run: () => removeAmbientObject(target.id, target.name, target.system),
  }),
  fleet: (target) => ({
    label: t(DELETE_FLEET),
    op: deleteFleetOp(target.id),
    run: () => deleteFleet(target.id, target.name),
  }),
  fleets: ({ ids }) => ({
    label: t("ops.delete", { what: msg("counts.fleet", { n: ids.length }) }),
    op: deleteFleetsOp(ids),
    run: () => deleteFleets(ids),
  }),
  leader: ({ leader, empire }) => ({
    label: t(DISMISS_LEADER),
    op: dismissLeaderOp(leader.id),
    run: () => dismissLeader(leader, empire),
  }),
  system: (target) => ({
    label: t(DELETE_SYSTEM),
    op: deleteSystemOp(target.id),
    run: () => removeSystems([target.id]),
  }),
};

function deletionOf<K extends Kind>(
  target: Extract<DeletionTarget, { kind: K }>,
  setting: Setting,
): Deletion {
  return DELETIONS[target.kind as K](target, setting);
}

/**
 * The deletion of `target`: its label, why the core refuses it (null when it would apply,
 * undefined until the core has answered) and the confirmed deletion itself.
 */
export function useDeletion(target: DeletionTarget): {
  label: string;
  refusal: string | null | undefined;
  run: () => Promise<boolean>;
} {
  useT();
  const documentKind = useFileSessionStore((s) => s.kind);
  const types = useGameDataStore((s) => s.megastructureTypes);
  const { label, op, run } = deletionOf(target, { documentKind, types });
  const refusal = useOpCheck(op, "system" in target ? target.system : null);
  return { label, refusal, run };
}
