import type { KnownProblem } from "../generated/KnownProblem";
import type { Op } from "../generated/Op";
import type { TurnedOffEdit } from "../generated/TurnedOffEdit";
import { t, type MessageKey } from "./i18n";
import { listed } from "./text";

export type OpName = Op["type"];

/** The op one press sends, or every op it sends. */
type Press = OpName | readonly OpName[];

/** What a control that only opens the way to edits leads to, one entry for each press it offers. */
export interface Opens {
  opens: readonly Press[];
}

/** What a control sends: the ops of one press, or the presses it leads to. */
export type Sends = Press | Opens;

/** The ops `op` names: its own, and those of each edit in a batch. */
export function opNames(op: Op): OpName[] {
  return op.type === "Batch" ? op.ops.flatMap(opNames) : [op.type];
}

/**
 * What the player is told where an edit is offered, `problems` being the core's list in its order.
 * A control that opens the way to several is told of one only when each has a problem: a warning
 * before an edit that is off, since the way to the warned one stays open.
 */
export function problemOf(
  problems: readonly KnownProblem[],
  sends: Sends,
): KnownProblem | undefined {
  if (typeof sends === "object" && "opens" in sends) {
    const found = sends.opens.map((press) => problemOf(problems, press));
    if (found.includes(undefined)) return undefined;
    return found.find((problem) => problem?.level === "warn") ?? found[0];
  }
  const ops = typeof sends === "string" ? [sends] : sends;
  return problems.find((problem) => problem.content === null && names(problem, ops));
}

/** Whether only the core can say what holds for the ops: a problem is limited to some definitions. */
export function needsCore(problems: readonly KnownProblem[], sends: readonly OpName[]): boolean {
  return problems.some((problem) => problem.content !== null && names(problem, sends));
}

function names(problem: KnownProblem, sends: readonly OpName[]): boolean {
  return sends.some((op) => problem.ops.includes(op));
}

/** The edits turned off for one Stellaris version, or whatever the version for `null`. */
export interface TurnedOff {
  version: string | null;
  edits: { title: string; issue: number | null }[];
}

/** The edits of `problems` that are off, by the version they are off for, each title once. */
export function turnedOff(problems: readonly KnownProblem[]): TurnedOff[] {
  const groups = new Map<string | null, TurnedOff>();
  for (const { level, version, title, issue } of problems) {
    if (level !== "off") continue;
    const group = groups.get(version) ?? { version, edits: [] };
    groups.set(version, group);
    if (!group.edits.some((edit) => edit.title === title && edit.issue === issue)) {
      group.edits.push({ title, issue });
    }
  }
  return [...groups.values()];
}

const HARM_IN_GAME: Record<KnownProblem["harm"], MessageKey> = {
  crash: "status.turned_off.crash_in",
  lost: "status.turned_off.lost_in",
  wrong: "status.turned_off.wrong_in",
  unchecked: "status.turned_off.unchecked_in",
};

const HARM: Record<KnownProblem["harm"], MessageKey> = {
  crash: "status.turned_off.crash",
  lost: "status.turned_off.lost",
  wrong: "status.turned_off.wrong",
  unchecked: "status.turned_off.unchecked",
};

/** What the edits already made can do to the save, a sentence for each harm and version. */
export function turnedOffLines(edits: readonly TurnedOffEdit[]): string[] {
  const groups = new Map<string, KnownProblem[]>();
  for (const { problem } of edits) {
    const key = JSON.stringify([problem.harm, problem.version]);
    groups.set(key, [...(groups.get(key) ?? []), problem]);
  }
  return [...groups.values()].map((problems) => {
    const [{ harm, version }] = problems;
    const titles = listed([...new Set(problems.map((problem) => problem.title))], "and");
    return version === null
      ? t(HARM[harm], { n: problems.length, titles })
      : t(HARM_IN_GAME[harm], { n: problems.length, titles, version });
  });
}
