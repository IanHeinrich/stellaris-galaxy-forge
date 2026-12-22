import type { KnownProblem } from "../generated/KnownProblem";
import type { TurnedOffEdit } from "../generated/TurnedOffEdit";
import { t, type MessageKey } from "./i18n";
import { listed } from "./text";

/** The edits with a known problem for one Stellaris version, or whatever the version for `null`. */
export interface ProblemGroup {
  level: KnownProblem["level"];
  version: string | null;
  edits: Pick<KnownProblem, "title" | "issue">[];
}

const COUNT: Record<KnownProblem["level"], { game: MessageKey; app: MessageKey }> = {
  off: { game: "chrome.known_problems.off_game", app: "chrome.known_problems.off_app" },
  warn: { game: "chrome.known_problems.warn_game", app: "chrome.known_problems.warn_app" },
};

/** How many edits `group` has, and what holds for them. */
export function groupCount({ level, version, edits }: ProblemGroup): string {
  const n = edits.length;
  return version === null ? t(COUNT[level].app, { n }) : t(COUNT[level].game, { n, version });
}

/** `problems` by their level and the version they are for, each title once. */
export function problemGroups(problems: readonly KnownProblem[]): ProblemGroup[] {
  const groups = new Map<string, ProblemGroup>();
  for (const { level, version, title, issue } of problems) {
    const key = JSON.stringify([level, version]);
    const group = groups.get(key) ?? { level, version, edits: [] };
    groups.set(key, group);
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
