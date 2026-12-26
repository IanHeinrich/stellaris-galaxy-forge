import { create } from "zustand";
import * as ipc from "../../api/ipc";
import type { EditResult } from "../../generated/EditResult";
import type { LeaderView } from "../../generated/LeaderView";
import type { NewParagon } from "../../generated/NewParagon";
import { t } from "../../lib/i18n/index";
import { newSeed } from "../../lib/random";
import { applyOp, runOp } from "../editor/editorEdits";

/** The last level a raise took a leader to, by which their page tells a raise that brought no picks. */
export interface LeaderEditsState {
  raised: { leader: number; level: number } | null;
  /** Sets the level of `leader`, whom country `country` owns, with the trait picks a raise brings. */
  setLevel(country: number, leader: LeaderView, level: number): Promise<void>;
  clear(): void;
}

export const useLeaderEditsStore = create<LeaderEditsState>((set) => ({
  raised: null,

  async setLevel(country, { id, level: old }, level) {
    const applied = await applyOp(() => ipc.leaderLevelOp(country, id, level));
    if (applied) set({ raised: level > old ? { leader: id, level } : null });
  },

  clear: () => set({ raised: null }),
}));

/** The id and name of a leader an edit added. */
export type AddedLeader = Pick<LeaderView, "id" | "name">;

/** The leader `edit` added under `name`, by the id it gave them. */
function leaderIn(edit: EditResult, name: LeaderView["name"]): AddedLeader | null {
  const addr = edit.touched_entities.find(({ kind }) => kind === "leader");
  return addr === undefined ? null : { id: addr.id, name };
}

/**
 * Rolls a level 1 leader of class `leaderClass` and adds them to the leaders of save country
 * `country`, in one edit. Answers their id and name, or null when the add was refused.
 */
export async function addLeader(country: number, leaderClass: string): Promise<AddedLeader | null> {
  let name: LeaderView["name"] | undefined;
  const edit = await runOp(async () => {
    const leader = await ipc.rollNewLeader(country, leaderClass, newSeed());
    if (leader === null) throw new Error(t("entity.leader_picker.takes_none"));
    name = leader.name;
    return { type: "AddLeader", country, leader };
  });
  return edit && name !== undefined ? leaderIn(edit, name) : null;
}

/**
 * Adds `paragon` to the leaders of save country `country`. Answers their id and name, or null
 * when the add was refused.
 */
export async function addParagon(
  country: number,
  paragon: NewParagon,
): Promise<AddedLeader | null> {
  const edit = await runOp({ type: "AddParagon", country, paragon });
  return edit && leaderIn(edit, paragon.name);
}
