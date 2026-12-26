import { create } from "zustand";
import * as ipc from "../../api/ipc";
import type { KnownProblem } from "../../generated/KnownProblem";
import { PREF_KEYS } from "../app/prefKeys";
import { isString, prefField } from "../app/prefs";
import { latest } from "../reads";

export interface KnownProblemsState {
  /** The edits known to be broken for the open document. */
  problems: readonly KnownProblem[];
  /** The installed Stellaris version, when no edit has been tested on one as new. */
  uncheckedGame: string | null;
  /** The problem of the edit just made or refused, until the player closes its dialog. */
  told: KnownProblem | null;
  /** Whether the dialog listing the problems is open. */
  listOpen: boolean;
  /** The warnings already told since the app started, by title. */
  warned: readonly string[];
  /** Each list of problems whose notice was dismissed, as `listKey` writes it. */
  dismissed: readonly string[];
  /** The Stellaris version whose notice was last dismissed; `""` for none. */
  dismissedGame: string;
  /** Reads what holds for the open document. */
  read(): Promise<void>;
  /** Tells the player of `problem`: each time for an edit refused, once for one warned of. */
  tell(problem: KnownProblem): void;
  /** Closes what `tell` opened. */
  closeTold(): void;
  openList(): void;
  closeList(): void;
  /** Puts away the notice for the problems and the game version named now. */
  dismiss(): void;
  /** Forgets the open document's problems, as for a new document. */
  reset(): void;
}

const DISMISSED_GAME = prefField(PREF_KEYS.uncheckedGame, "", isString);

/** What the notice lists of `problems`, as one value to compare. */
function listKey(problems: readonly KnownProblem[]): string {
  return JSON.stringify(problems);
}

/** Whether the notice lists the problems: there are some, and it wasn't dismissed for them. */
export function listShown({
  problems,
  dismissed,
}: Pick<KnownProblemsState, "problems" | "dismissed">): boolean {
  return problems.length > 0 && !dismissed.includes(listKey(problems));
}

/** The Stellaris version the notice says has not been checked; null for none, or once dismissed. */
export function uncheckedShown({
  uncheckedGame,
  dismissedGame,
}: Pick<KnownProblemsState, "uncheckedGame" | "dismissedGame">): string | null {
  return uncheckedGame === dismissedGame ? null : uncheckedGame;
}

const reads = latest();

const NOTHING = {
  problems: [] as readonly KnownProblem[],
  uncheckedGame: null as string | null,
  told: null as KnownProblem | null,
  listOpen: false,
};

export const useKnownProblemsStore = create<KnownProblemsState>((set, get) => ({
  ...NOTHING,
  warned: [],
  dismissed: [],
  dismissedGame: DISMISSED_GAME.read(),

  async read() {
    const mine = reads.next();
    try {
      const { problems, unchecked_game } = await ipc.knownProblems();
      if (!reads.is(mine)) return;
      set({ problems, uncheckedGame: unchecked_game });
    } catch {
      // The core still refuses an edit that is off, and says why.
    }
  },

  tell(problem) {
    const { warned } = get();
    if (problem.level === "warn") {
      if (warned.includes(problem.title)) return;
      set({ warned: [...warned, problem.title] });
    }
    set({ told: problem });
  },

  closeTold() {
    set({ told: null });
  },

  openList() {
    set({ listOpen: true });
  },

  closeList() {
    set({ listOpen: false });
  },

  dismiss() {
    const { problems, dismissed, uncheckedGame, dismissedGame } = get();
    if (uncheckedGame !== null) DISMISSED_GAME.save(uncheckedGame);
    set({
      dismissed: listShown(get()) ? [...dismissed, listKey(problems)] : dismissed,
      dismissedGame: uncheckedGame ?? dismissedGame,
    });
  },

  reset() {
    reads.next();
    set(NOTHING);
  },
}));
