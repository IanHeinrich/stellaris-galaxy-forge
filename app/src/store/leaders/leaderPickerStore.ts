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
import { applyOp } from "../editor/editorEdits";
import { WAITING, type Read } from "../../lib/read";
import { useGameDataStore } from "../gameDataStore";
import { heldRead } from "../pickers/heldRead";
import { useOpCheckStore } from "../app/opCheckStore";
import { addLeader, addParagon } from "./leaderEdits";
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
   * Hires, adds or moves `row`'s leader here, and says so. Does nothing while another add runs, or
   * until what it left is read.
   */
  add(row: LeaderPickRow): Promise<void>;
}

/** Whether an add runs, or the candidates it left are still being read. */
let adding = false;

/** Adds or moves the leader of `pick` to country `country`; false when that was refused. */
async function take(
  pick: Exclude<LeaderPick, { kind: "candidate" }>,
  country: number,
): Promise<boolean> {
  if (pick.kind === "new") return (await addLeader(country, pick.view.key)) !== null;
  switch (pick.act.kind) {
    case "move":
      return applyOp(moveLeaderOp(pick.act.leader.id, country));
    case "add":
      return (await addParagon(country, pick.act.paragon)) !== null;
    case "gray":
    case "here":
    case "refused":
      return false;
  }
}

export const useLeaderPickerStore = create<LeaderPickerState>((set, get) => {
  const slice = pickerSlice<string, LeaderView, LeaderTarget>(set, get, {
    keyOf: ({ country, edits }) => `${country}|${edits}`,
    read: async ({ country }) => (await ipc.getLeaderCandidates(country)).leaders,
    addsOnce: true,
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

    noteGameData() {
      if (get().target === null) paragons.clear();
      slice.noteGameData();
      const { target } = get();
      if (target !== null) void paragons.read(target, true);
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
        get().say(added, label);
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
        if (!(await take(pick, target.country))) return;
        const moved = pick.kind === "paragon" && pick.act.kind === "move";
        await stayOpen(
          t(moved ? "entity.leader_picker.moved" : "entity.leader_picker.added", { name: label }),
        );
      } finally {
        adding = false;
      }
    },
  };
});
