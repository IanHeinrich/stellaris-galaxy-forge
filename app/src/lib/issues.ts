import type { GalaxySizeView } from "../generated/GalaxySizeView";
import type { IssueCode } from "../generated/IssueCode";
import type { Severity } from "../generated/Severity";
import type { SystemNode } from "../generated/SystemNode";
import { messageText, msg, t, type MessageRef } from "./i18n";

/** The codes the app raises on its own, which the validator's list does not carry. */
export type NoteCode =
  | "scenario_name_duplicate"
  | "reserved_spawns_missing"
  | "galaxy_size_exceeded"
  | "initializer_over_limit";

export type AppIssueCode = IssueCode | NoteCode;

/** A validator issue or one of the app's own notes: one shape, a code from either list. */
export interface AppIssue {
  severity: Severity;
  code: AppIssueCode;
  message: MessageRef;
  /** The systems involved, in the order the message names them. */
  systems: number[];
  /**
   * A note on how the document came to be, not a finding the validator would make again: it
   * stays out of the baseline, counts as new, and outlives every edit.
   */
  note: boolean;
}

/** What `issue` says, in the language shown. */
export function issueMessage(issue: AppIssue): string {
  return messageText(issue.message);
}

/** Where in the save the entry stands that `issue` says can't be read, such as `country 0`. */
export function damagedPlace(issue: AppIssue): string | null {
  const at = issue.code === "entry_skipped" ? issue.message.args?.at : undefined;
  return typeof at === "string" ? at : null;
}

/** Whether `issue` is of a system whose position can't be read, which the map shows at the centre. */
export function isPositionDamaged(issue: AppIssue): boolean {
  return issue.message.key === "validation.entry_skipped.position";
}

/**
 * The name of entry `id` of the save's `section`, marked as damaged, or null where none of `issues`
 * says it can't be read.
 */
export function damagedName(
  issues: readonly AppIssue[],
  section: "country" | "galactic_object",
  id: number,
): string | null {
  const place = `${section} ${id}`;
  const entry = issues.find((issue) => damagedPlace(issue) === place)?.message.args?.entry;
  return entry === undefined ? null : t("entity.damaged", { name: entry });
}

/** Whether `a` and `b` say the same thing. */
export function sameMessage(a: AppIssue, b: AppIssue): boolean {
  return JSON.stringify(a.message) === JSON.stringify(b.message);
}

/** Whether `issue` is a link in the save that no longer holds, which only a save looks for. */
function isLink(issue: AppIssue): boolean {
  return issue.code === "reference_broken" || issue.code === "reference_mismatch";
}

/**
 * Whether saving with `issue` unresolved is worth a question: a warning or error the validator
 * found, or the one note under which the map will not play as designed. A save looks for broken
 * links afresh and asks about them itself.
 */
export function blocksSave(issue: AppIssue): boolean {
  if (issue.severity === "info" || isLink(issue)) return false;
  return !issue.note || issue.code === "reserved_spawns_missing";
}

/** The note on another scenario file in the mod's folder whose header lists the same name. */
export function duplicateNameNote(name: string, file: string): AppIssue {
  return {
    severity: "warning",
    code: "scenario_name_duplicate",
    message: msg("edits.issues.duplicate_name", { name, file }),
    systems: [],
    note: true,
  };
}

/** The note on reserved seats in a playset that does not load the Reserved Spawns submod. */
export function reservedSpawnsNote(systems: number[]): AppIssue {
  return {
    severity: "warning",
    code: "reserved_spawns_missing",
    message: msg("edits.issues.reserved_spawns"),
    systems,
    note: true,
  };
}

/** How far past the game's largest galaxy size a scenario may go before it is noted. */
export const GALAXY_SIZE_MARGIN = 1.25;

/** Whether `systems` is far enough past the largest size to be worth a note. */
export function exceedsGalaxySize(systems: number, largest: GalaxySizeView): boolean {
  return systems > largest.num_stars * GALAXY_SIZE_MARGIN;
}

/** The note on a scenario with far more systems than the game's largest galaxy size. */
export function galaxySizeNote(systems: number, largest: GalaxySizeView): AppIssue {
  return {
    severity: "warning",
    code: "galaxy_size_exceeded",
    message: msg("edits.issues.galaxy_size", {
      n: systems,
      size: largest.label,
      stars: msg("counts.star", { n: largest.num_stars }),
    }),
    systems: [],
    note: true,
  };
}

/**
 * One note per initializer more systems use than the game's `max_instances` for it allows,
 * naming those systems. `limits` holds the initializers that state a limit.
 */
export function initializerLimitNotes(
  systems: Iterable<SystemNode>,
  limits: ReadonlyMap<string, number>,
): AppIssue[] {
  const users = new Map<string, number[]>();
  for (const s of systems) {
    if (!limits.has(s.initializer)) continue;
    const ids = users.get(s.initializer);
    if (ids) ids.push(s.id);
    else users.set(s.initializer, [s.id]);
  }
  return [...users].flatMap(([initializer, ids]): AppIssue[] => {
    const max = limits.get(initializer)!;
    if (ids.length <= max) return [];
    return [
      {
        severity: "warning",
        code: "initializer_over_limit",
        message: msg(
          max === 1 ? "edits.issues.initializer_once" : "edits.issues.initializer_times",
          {
            n: ids.length,
            initializer,
            times: msg("counts.time", { n: max }),
          },
        ),
        systems: ids,
        note: true,
      },
    ];
  });
}
