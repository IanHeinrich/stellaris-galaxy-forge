import { create } from "zustand";
import * as ipc from "../../api/ipc";
import type { AddSystemPicks } from "../../generated/AddSystemPicks";
import type { PickSummary } from "../../generated/PickSummary";
import type { SpecialLayout } from "../../generated/SpecialLayout";
import { WAITING, type Read } from "../../lib/read";
import { useGameDataStore } from "../gameDataStore";
import { heldRead } from "../pickers/heldRead";
import { keyedReads, latest } from "../reads";

/** A star class a rolled system can have, named as the game names it, with its odds. */
export interface GeneratorStarClass {
  key: string;
  label: string;
  /** How often a pick of this class draws it. */
  odds: number;
  /** How often a pick of no class rolls it: zero for a class only special layouts make. */
  randomOdds: number;
}

/** A star class row of the add and reroll pickers, with its card once the picks are read. */
export interface StarClassPick extends Pick<GeneratorStarClass, "key" | "label"> {
  summary?: PickSummary;
}

export interface GeneratorState {
  /** What the Add system menu offers for the open save, each with its card. */
  picks: Read<AddSystemPicks>;
  /** What `file_star_class` answered for each set of stars asked of `fileStars`, by `starsKey`. */
  filed: ReadonlyMap<string, FiledClass>;
  /** Asks which class `stars`, in slot order, are filed under, unless it is known or on its way. */
  fileStars(stars: readonly string[]): void;
  /**
   * Reads the picks for the open save again, since each add changes what the galaxy holds. The
   * last ones stay until the new ones land; a no-op without game data.
   */
  refreshPicks(): void;
  /** Forgets the picks, which belong to the document that was open. */
  clearPicks(): void;
  clear(): void;
}

/** The class a set of stars is filed under, or why the core would not say. */
export type FiledClass = { kind: "filed"; starClass: string } | { kind: "refused"; reason: string };

/** The key `filed` holds a set of stars under. */
export function starsKey(stars: readonly string[]): string {
  return stars.join("+");
}

export const useGeneratorStore = create<GeneratorState>((set, get) => {
  const filing = keyedReads((asks: string[][]) => ipc.fileStarClass(asks[0]), {
    key: starsKey,
    batch: 1,
    answered([stars], starClass: string) {
      const filed: FiledClass = { kind: "filed", starClass };
      set({ filed: new Map(get().filed).set(starsKey(stars), filed) });
    },
    failed([stars], message) {
      const refused: FiledClass = { kind: "refused", reason: message };
      set({ filed: new Map(get().filed).set(starsKey(stars), refused) });
    },
  });
  /** Each ask of the picks reads them afresh. */
  const asks = latest();
  const picksRead = heldRead<number, AddSystemPicks>(
    () => ipc.getAddSystemPicks(),
    String,
    (picks) => set({ picks }),
  );
  return {
    picks: WAITING,
    filed: new Map(),

    fileStars(stars) {
      if (stars.length === 0 || get().filed.get(starsKey(stars))?.kind === "filed") return;
      void filing.read([[...stars]]);
    },

    refreshPicks() {
      if (useGameDataStore.getState().status !== "ready") return;
      void picksRead.read(asks.next(), true);
    },

    clearPicks() {
      picksRead.clear();
    },

    clear() {
      filing.clear();
      if (get().filed.size > 0) set({ filed: new Map() });
      get().clearPicks();
    },
  };
});

/** The star classes a rolled system can take: the picks' when read, else the plain list. */
export function starClassPicks(
  picks: AddSystemPicks | null,
  starClasses: readonly GeneratorStarClass[] | null,
): StarClassPick[] {
  return (
    picks?.star_classes.map((p) => ({ key: p.key, label: p.name, summary: p.summary })) ??
    starClasses?.map((c) => ({ key: c.key, label: c.label })) ??
    []
  );
}

/** The Special menu layout a system's initializer names, or null for a regular system. */
export function specialFor(
  picks: AddSystemPicks | null,
  initializer: string,
): SpecialLayout | null {
  return picks?.special.find((p) => p.layout.key === initializer)?.layout ?? null;
}
