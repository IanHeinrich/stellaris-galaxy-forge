import { create } from "zustand";
import * as ipc from "../api/ipc";
import type { KnownProblem } from "../generated/KnownProblem";
import type { Op } from "../generated/Op";
import { PREF_KEYS } from "./prefKeys";
import { isString, prefField } from "./prefs";
import { latest } from "./reads";

export interface KnownProblemsState {
  /** The edits known to be broken for the open document; the first naming an op answers for it. */
  problems: readonly KnownProblem[];
  /** The installed Stellaris version, when no edit has been tested on one as new. */
  uncheckedGame: string | null;
  /** What the core said of one op with the definitions it names, by the op's JSON. */
  answers: ReadonlyMap<string, KnownProblem | null>;
  /** Each set of turned-off edits whose notice was dismissed, as `offKey` writes it. */
  dismissed: readonly string[];
  /** The Stellaris version whose notice was last dismissed; `""` for none. */
  dismissedGame: string;
  /** Reads what holds for the open document. */
  read(): Promise<void>;
  /** Asks the core about `op`, once for the problems read. */
  ask(op: Op): void;
  /** Puts away the notice for the edits off now and the game version named now. */
  dismiss(): void;
  /** Forgets the open document's problems, as for a new document. */
  reset(): void;
}

const DISMISSED_GAME = prefField(PREF_KEYS.uncheckedGame, "", isString);

/** The turned-off edits of `problems`, as one value to compare. */
function offKey(problems: readonly KnownProblem[]): string {
  return JSON.stringify(problems.filter((problem) => problem.level === "off"));
}

/** Whether the notice shows the edits turned off: there are some, and it wasn't dismissed for them. */
export function offShown({
  problems,
  dismissed,
}: Pick<KnownProblemsState, "problems" | "dismissed">): boolean {
  return (
    problems.some((problem) => problem.level === "off") && !dismissed.includes(offKey(problems))
  );
}

/** The Stellaris version the notice says has not been checked; null for none, or once dismissed. */
export function uncheckedShown({
  uncheckedGame,
  dismissedGame,
}: Pick<KnownProblemsState, "uncheckedGame" | "dismissedGame">): string | null {
  return uncheckedGame === dismissedGame ? null : uncheckedGame;
}

const reads = latest();
let asked = new Set<string>();

const NOTHING = {
  problems: [] as readonly KnownProblem[],
  uncheckedGame: null as string | null,
  answers: new Map() as ReadonlyMap<string, KnownProblem | null>,
};

export const useKnownProblemsStore = create<KnownProblemsState>((set, get) => ({
  ...NOTHING,
  dismissed: [],
  dismissedGame: DISMISSED_GAME.read(),

  async read() {
    const mine = reads.next();
    try {
      const { problems, unchecked_game } = await ipc.knownProblems();
      if (!reads.is(mine)) return;
      asked = new Set();
      set({ problems, uncheckedGame: unchecked_game, answers: new Map() });
    } catch {
      // The core still refuses an edit that is off, and says why.
    }
  },

  ask(op) {
    const key = JSON.stringify(op);
    if (asked.has(key)) return;
    asked.add(key);
    const { problems } = get();
    void ipc
      .knownProblem(op)
      .catch(() => null)
      .then((problem) => {
        if (get().problems === problems) {
          set({ answers: new Map([...get().answers, [key, problem]]) });
        }
      });
  },

  dismiss() {
    const { problems, dismissed, uncheckedGame, dismissedGame } = get();
    if (uncheckedGame !== null) DISMISSED_GAME.save(uncheckedGame);
    set({
      dismissed: offShown(get()) ? [...dismissed, offKey(problems)] : dismissed,
      dismissedGame: uncheckedGame ?? dismissedGame,
    });
  },

  reset() {
    reads.next();
    asked = new Set();
    set(NOTHING);
  },
}));
