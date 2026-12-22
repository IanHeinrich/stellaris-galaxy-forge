/**
 * Editing a pre-FTL civilisation of the open save. Command and argument names match
 * `app/src-tauri/src/commands/pre_ftl.rs`.
 */
import { invoke } from "@tauri-apps/api/core";
import type { Op } from "../generated/Op";

/** The op that moves country `country` to `age`, for `applyOp`. See `pre_ftl_age_op`. */
export function preFtlAgeOp(country: number, age: string): Promise<Op> {
  return invoke<Op>("pre_ftl_age_op", { country, age });
}

/**
 * The op that takes country `country` out of the galaxy and leaves its homeworld as a civilisation
 * that destroys itself does, for `applyOp`. See `nuke_pre_ftl_op`.
 */
export function nukePreFtlOp(country: number): Promise<Op> {
  return invoke<Op>("nuke_pre_ftl_op", { country });
}
