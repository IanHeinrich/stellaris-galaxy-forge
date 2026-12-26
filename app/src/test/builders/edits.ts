import type { HistoryEntry } from "../../generated/HistoryEntry";
import type { Issue } from "../../generated/Issue";
import type { KnownProblem } from "../../generated/KnownProblem";
import { messageText, msg, type MessageRef } from "../../lib/i18n";
import { detail } from "./common";

/** The one `Issue` builder: a warning on no system, a finding the validator would make again. */
export function appIssue(over: Partial<Issue> = {}): Issue {
  return {
    severity: "warning",
    code: "system_isolated",
    message: detail(""),
    systems: [],
    note: false,
    ...over,
  };
}

/** The issue of the entry at `at`, such as `country 3`, that can't be read and is called `entry`. */
export function damagedPart(at: string, entry: string, over: Partial<Issue> = {}): Issue {
  const args = { entry, at, detail: "'=' without a key at byte 36" };
  return appIssue({
    code: "entry_skipped",
    message: msg("validation.entry_skipped.whole", args),
    ...over,
  });
}

/**
 * Matches a description that reads `text` in English, for an expectation on an op or entry
 * that holds the message the core or the app sends.
 */
export function described(text: string) {
  return {
    asymmetricMatch: (actual: unknown) =>
      (typeof actual === "string" ? actual : messageText(actual as MessageRef)) === text,
    toString: () => "Described",
    toAsymmetricMatcher: () => `described(${JSON.stringify(text)})`,
  };
}

/** A test's own description of an edit: "Set {what}". */
export function said(what: string): MessageRef {
  return msg("ops.set", { what });
}

/** One step of the change log. */
export function historyEntry(
  seq = 1,
  description: MessageRef = said(`change ${seq}`),
): HistoryEntry {
  return { seq, description };
}

/** An edit that crashes Stellaris 4.7 and is turned off, whatever the op names. */
export function knownProblem(over: Partial<KnownProblem> = {}): KnownProblem {
  return {
    ops: ["DeleteMegastructure"],
    content: null,
    level: "off",
    harm: "crash",
    title: "Deleting a megastructure",
    issue: 412,
    version: "4.7",
    fixed_by_update: false,
    message: msg("errors.op.turned_off.crash.game", { version: "4.7" }),
    ...over,
  };
}
