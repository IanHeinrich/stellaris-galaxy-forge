import type { Op } from "../generated/Op";
import { messageText } from "../lib/i18n";
import { needsCore, opNames, problemOf, type Sends } from "../lib/knownProblems";
import { useKnownProblemsStore } from "../store/knownProblemsStore";
import { useT } from "../store/languageStore";

/** What a control says of the edit it sends: why it is turned off, or what may go wrong with it. */
export interface KnownProblemText {
  off?: string;
  warning?: string;
}

/**
 * What is known to be broken about the ops a control `sends`; a problem with any of them holds
 * for the control. `op` is the op itself, for a problem limited to some definitions: only the
 * core matches those, and it is asked only while there is one. It asks from the render, as
 * `useOpCheck` does. Null sends nothing.
 */
export function useKnownProblem(sends: Sends | null, op: Op | null = null): KnownProblemText {
  useT();
  const problems = useKnownProblemsStore((s) => s.problems);
  const answers = useKnownProblemsStore((s) => s.answers);
  const ask = useKnownProblemsStore((s) => s.ask);
  if (problems.length === 0) return {};
  const named = sends === null ? undefined : problemOf(problems, sends);
  let found = named;
  if (op !== null && named?.level !== "off" && needsCore(problems, opNames(op))) {
    const answer = answers.get(JSON.stringify(op));
    if (answer === undefined) ask(op);
    found = answer ?? named;
  }
  if (found === undefined) return {};
  const text = messageText(found.message);
  return found.level === "off" ? { off: text } : { warning: text };
}

/** Whether an edit of `sends` is turned off now, for a key that stands in for the control. */
export function isTurnedOff(sends: Sends | null): boolean {
  const { problems } = useKnownProblemsStore.getState();
  return sends !== null && problemOf(problems, sends)?.level === "off";
}

/**
 * What a control that `sends` an edit shows: why it takes none, the edit being turned off before
 * a reason of its own, and its tooltip while it does, a warning in place of its own. `name` is
 * what a control with no text of its own is called: its tooltip, or that name, stays above why
 * the edit is turned off or warned of.
 */
export function useSending({
  sends,
  op,
  disabledReason,
  title,
  name,
}: {
  sends: Sends | null;
  op?: Op;
  disabledReason?: string;
  title?: string;
  name?: string;
}): { disabledReason?: string; title?: string } {
  const { off, warning } = useKnownProblem(sends, op);
  const under = (problem: string | undefined) =>
    problem === undefined || name === undefined ? problem : `${title ?? name}\n${problem}`;
  return { disabledReason: under(off) ?? disabledReason, title: under(warning) ?? title };
}
