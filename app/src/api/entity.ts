/**
 * Reading one system or entity of the open document, and searching it.
 * Command and argument names match `app/src-tauri/src/commands/entity.rs`.
 */
import { invoke } from "./invoke";
import type { EntityAddr } from "../generated/EntityAddr";
import type { EntityKind } from "../generated/EntityKind";
import type { EntitySchema } from "../generated/EntitySchema";
import type { EntitySource } from "../generated/EntitySource";
import type { EntityView } from "../generated/EntityView";
import type { Op } from "../generated/Op";
import type { SearchResult } from "../generated/SearchResult";
import type { SystemDetail } from "../generated/SystemDetail";

/** One system with its neighbours resolved. Rejects with `SgfError` when no save is open or `id` is unknown. */
export function getSystem(id: number): Promise<SystemDetail> {
  return invoke<SystemDetail>("get_system", { id });
}

/**
 * What matches `query` by id, name or what a system holds, best first, at most `limit` of each
 * kind, with every system the matches locate.
 */
export function search(query: string, limit = 20): Promise<SearchResult> {
  return invoke<SearchResult>("search", { query, limit });
}

/** One level of an entity: the children at `path`, each flagged when an op changed it. */
export function getEntity(addr: EntityAddr, path: string[] = []): Promise<EntityView> {
  return invoke<EntityView>("get_entity", { addr, path });
}

/** An entity's current bytes with the ranges an op changed. */
export function getEntitySource(addr: EntityAddr): Promise<EntitySource> {
  return invoke<EntitySource>("get_entity_source", { addr });
}

/**
 * The op that writes the save's wormhole pair between systems `a` and `b` again at fresh ids, for
 * `applyOp`. See `renumber_wormhole_op` for what it refuses.
 */
export function renumberWormholeOp(a: number, b: number): Promise<Op> {
  return invoke<Op>("renumber_wormhole_op", { a, b });
}

/** The labelled fields of a kind; keys outside it render raw. */
export function getEntitySchema(kind: EntityKind): Promise<EntitySchema> {
  return invoke<EntitySchema>("get_entity_schema", { kind });
}
