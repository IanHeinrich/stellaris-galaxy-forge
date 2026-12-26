import { create } from "zustand";
import * as ipc from "../../api/ipc";
import type { LeaderView } from "../../generated/LeaderView";
import type { ParagonChoice } from "../../generated/ParagonChoice";
import type { PickTarget } from "../../lib/details/picker";
import { t } from "../../lib/i18n/index";
import {
  addGrayOp,
  hireLeaderOp,
  moveLeaderOp,
  type LeaderPick,
  type LeaderPickRow,
} from "../../lib/leaders/leaderRoster";
import { leaderName } from "../../lib/names";
import { applyOp } from "../editor/editorEdits";
import { WAITING, type Read } from "../../lib/read";
import { useGameDataStore } from "../gameDataStore";
import { heldRead } from "../pickers/heldRead";
import { leaderEntry, useInspectorStore } from "../inspectorStore";
import { useOpCheckStore } from "../app/opCheckStore";
import { addLeader, addParagon, type AddedLeader } from "./leaderEdits";
import { pickerSlice, stillOn, type PickerState } from "../pickers/pickerSlice";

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
  /** Every paragon as the save has them and the target's empire can take them. */
  paragons: Read<ParagonChoice[]>;
  /** Reads the paragons again after a read that failed. */
  readParagons(): void;
  /**
   * Hires `row`'s candidate or sends for Gray and stays open, or takes the leader it adds or moves
   * here and opens their page. Does nothing while another add runs, or until what it left is read.
   */
  add(row: LeaderPickRow): Promise<void>;
}

/** Whether an add runs, or the candidates it left are still being read. */
let adding = false;

/** Takes the leader `pick` adds or moves to country `country`, or null when that was refused. */
async function take(
  pick: Exclude<LeaderPick, { kind: "candidate" }>,
  country: number,
): Promise<AddedLeader | null> {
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
    addTakesRow: true,
  });

  const paragons = heldRead(
    ({ country }: LeaderTarget) => ipc.getParagons(country),
    ({ country, edits }) => `${useGameDataStore.getState().version}|${country}|${edits}`,
    (paragons: Read<ParagonChoice[]>) => set({ paragons }),
  );
  return {
    ...slice,
    paragons: WAITING,

    async open(target) {
      const keep = stillOn(get(), target);
      await Promise.all([slice.open(target), paragons.read(target, keep)]);
    },

    readParagons() {
      const { target } = get();
      if (target !== null) void paragons.read(target);
    },

    close() {
      paragons.drop();
      slice.close();
    },

    reset() {
      paragons.clear();
      slice.reset();
    },

    async add({ pick, label }) {
      const target = get().target;
      if (target === null || adding) return;
      if (pick.kind === "paragon" && paragons.reading()) return;
      const stayOpen = async (added: string) => {
        if (!stillOn(get(), target)) return;
        get().say(added);
        await get().open({ ...target, edits: useOpCheckStore.getState().edits });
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
