import type { FeZone } from "../generated/FeZone";
import type { Op } from "../generated/Op";
import type { SpawnScript } from "../generated/SpawnScript";
import { msg, type MessageKey, type MessageRef } from "./i18n";

type Entries<T> = ReadonlyArray<readonly [number, T]>;

/** `ops`, one or more, as one undo step: the op alone for one, else a Batch described `description`. */
export function oneStep(ops: readonly Op[], description: MessageRef): Op {
  return ops.length === 1 ? ops[0] : { type: "Batch", description, ops: [...ops] };
}

/** `a, b and c` as a description lists `parts`. */
export function listedMessage(parts: MessageRef[]): MessageRef {
  return msg("core.text", { text: { join: "and", items: parts } });
}

/** What an edit did, said of the place it did it: "Added a ring to 2 planets in Sol". */
export function doneIn(done: MessageRef, where: string): MessageRef {
  return msg("ops.done_in", { edit: done, place: where });
}

/**
 * One edit per system as one undo step: the op alone for one system, else a Batch described by
 * the plural message `key` counting them.
 */
function systemsBatch<T>(
  entries: Entries<T>,
  key: MessageKey,
  op: (system: number, value: T) => Op,
): Op {
  const ops = entries.map(([system, value]) => op(system, value));
  return oneStep(ops, msg(key, { n: ops.length }));
}

export function initializersOp(entries: Entries<string | null>): Op {
  return systemsBatch(entries, "ops.set_initializer_of", (system, initializer) => ({
    type: "SetInitializer",
    system,
    initializer,
  }));
}

export function spawnWeightsOp(entries: Entries<number | null>): Op {
  return systemsBatch(entries, "ops.set_spawn_weights", (system, base) => ({
    type: "SetSpawnWeight",
    system,
    base,
  }));
}

export function spawnScriptsOp(entries: Entries<SpawnScript | null>): Op {
  return systemsBatch(entries, "ops.set_spawn_scripts", (system, script) => ({
    type: "SetSpawnScript",
    system,
    script,
  }));
}

/** Each entry's zone as its own op, for a Batch the caller names. */
export function feZoneOps(entries: Entries<FeZone | null>): Op[] {
  return entries.map(([system, zone]) => ({ type: "SetFeZone", system, zone }));
}
