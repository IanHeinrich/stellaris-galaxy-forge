import { create } from "zustand";
import * as ipc from "../api/ipc";
import type { LeaderView } from "../generated/LeaderView";
import type { ParagonChoice } from "../generated/ParagonChoice";
import type { PickTarget } from "../lib/details/picker";
import { t } from "../lib/i18n";
import {
  addGrayOp,
  hireLeaderOp,
  moveLeaderOp,
  type LeaderPick,
  type LeaderPickRow,
} from "../lib/leaders/leaderRoster";
import { leaderName } from "../lib/names";
import { useEditorStore } from "./editorStore";
import { useGameDataStore } from "./gameDataStore";
import { leaderEntry, useInspectorStore } from "./inspectorStore";
import { useOpCheckStore } from "./opCheckStore";
import { pickerSlice, stillOn, type PickerState } from "./pickerSlice";
import { latest } from "./reads";

/** The empire page a picked leader joins. */
export interface LeaderTarget extends PickTarget {
  country: number;
  /** How many edits, undos and redos there have been, any of which may change what is offered. */
  edits: number;
}

/**
 * The Add leader picker on an empire's page. Its choices are the empire's candidates. The paragons
 * are read beside them, because the first read of the game's scripts takes longer.
 */
export interface LeaderPickerState extends PickerState<string, LeaderView, LeaderTarget> {
  /** Every paragon as the save has them and the target's empire can take them; `null` until read. */
  paragons: ParagonChoice[] | null;
  open(target: LeaderTarget): void;
  /**
   * Hires `row`'s candidate or sends for Gray and stays open, or takes the leader it adds or moves
   * here and opens their page. Does nothing while another add runs, or until what it left is read.
   */
  add(row: LeaderPickRow): Promise<void>;
}

/** Whether an add runs, or the candidates it left are still being read. */
let adding = false;
const paragonReads = latest();
/** The game data, empire and edit count the paragons were last asked for, and whether they came. */
let paragonsAsked = { of: "", landed: false };
/** The edit count of the add `added` tells of, which any other undoes or follows. */
let addedAt = 0;

/** Takes the leader `pick` adds or moves to country `country`, or null when that was refused. */
async function take(
  pick: Exclude<LeaderPick, { kind: "candidate" }>,
  country: number,
): Promise<Pick<LeaderView, "id" | "name"> | null> {
  const { applyOp, addLeader, addParagon } = useEditorStore.getState();
  if (pick.kind === "new") return addLeader(country, pick.view.key);
  switch (pick.act.kind) {
    case "add":
      return addParagon(country, pick.act.paragon);
    case "move": {
      const { leader } = pick.act;
      return (await applyOp(moveLeaderOp(leader.id, country))) ? leader : null;
    }
    case "gray":
    case "here":
    case "refused":
      return null;
  }
}

export const useLeaderPickerStore = create<LeaderPickerState>((set, get) => {
  const slice = pickerSlice<string, LeaderView, LeaderTarget>(set, get, {
    keyOf: ({ country, edits }) => `${country}|${edits}`,
    read: async ({ country }) => (await ipc.getLeaderCandidates(country)).leaders,
    loggedAs: "leader candidates",
    addTakesRow: true,
  });

  /** Reads the paragons `target` is offered; with `keep`, those held stay up until then. */
  async function loadParagons({ country, edits }: LeaderTarget, keep: boolean): Promise<void> {
    const of = `${useGameDataStore.getState().version}|${country}|${edits}`;
    if (paragonsAsked.of === of) return;
    const mine = paragonReads.next();
    paragonsAsked = { of, landed: false };
    if (!keep) set({ paragons: null });
    const paragons = await ipc.getParagons(country).catch((e: unknown): ParagonChoice[] => {
      console.warn("paragons", ipc.errorMessage(e));
      return [];
    });
    if (!paragonReads.is(mine)) return;
    paragonsAsked.landed = true;
    set({ paragons });
  }

  return {
    ...slice,
    paragons: null,

    open(target) {
      const keep = stillOn(get(), target);
      get().openOn(target);
      if (keep && target.edits !== addedAt) set({ added: null });
      get()
        .load(target)
        .catch(() => undefined);
      void loadParagons(target, keep);
    },

    reset() {
      slice.reset();
      paragonReads.next();
      paragonsAsked = { of: "", landed: false };
      set({ paragons: null });
    },

    async add({ pick, label }) {
      const target = get().target;
      if (target === null || adding) return;
      if (pick.kind === "paragon" && !paragonsAsked.landed) return;
      const { applyOp } = useEditorStore.getState();
      const stayOpen = async (added: string) => {
        if (!stillOn(get(), target)) return;
        const left = { ...target, edits: useOpCheckStore.getState().edits };
        addedAt = left.edits;
        set({ added });
        const paragons = loadParagons(left, true);
        await get()
          .load(left)
          .catch(() => undefined);
        await paragons;
      };
      adding = true;
      try {
        if (pick.kind === "candidate") {
          if (!(await applyOp(hireLeaderOp(pick.leader.id)))) return;
          await stayOpen(t("entity.leader_picker.hired", { name: label }));
          return;
        }
        if (pick.kind === "paragon" && pick.act.kind === "gray") {
          if (!(await applyOp(addGrayOp(target.country)))) return;
          await stayOpen(t("entity.leader_picker.gray_added", { name: label }));
          return;
        }
        const added = await take(pick, target.country);
        if (added === null || !stillOn(get(), target)) return;
        get().close();
        useInspectorStore.getState().open(leaderEntry(target.country, added.id, leaderName(added)));
      } finally {
        adding = false;
      }
    },
  };
});
