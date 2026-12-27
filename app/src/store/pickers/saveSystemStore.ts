import { create } from "zustand";
import * as ipc from "../../api/ipc";
import type { SavedSystemPreview } from "../../generated/SavedSystemPreview";
import { t } from "../../lib/i18n";
import { failed, ready, valueOf, WAITING, type Read } from "../../lib/read";
import { keptMoons, savedName, savedNameKeys } from "../../lib/savedSystems";
import { settledSystems, withTrackedSystem, type TrackedSystem } from "../editor/editorEdits";
import { useFileSessionStore } from "../fileSessionStore";
import { useGameDataStore } from "../gameDataStore";
import { latest } from "../reads";
import { useAddSystemStore } from "./addSystemStore";
import { useSavedSystemsStore } from "./savedSystemsStore";

/** What saving the system would keep, and how many moons its planets keep. */
export interface Kept extends SavedSystemPreview {
  moons: number;
}

/** The "Save to My systems" dialog. */
export interface SaveSystemState {
  /** The system of the open save it is for, by the id it had then; null while it is closed. */
  system: number | null;
  kept: Read<Kept>;
  /** The name as typed; null until the player changes it. */
  name: string | null;
  saving: boolean;
  /** Why the system wasn't saved. */
  failed: string | null;

  openFor(system: number): void;
  cancel(): void;
  setName(name: string): void;
  /**
   * Saves the system and closes, in place of the saved system `replace` when given. Without it, a
   * name another saved system has gets the next number.
   */
  save(replace?: string): Promise<void>;
}

const CLOSED = { system: null, kept: WAITING, name: null, saving: false, failed: null } as const;

export const useSaveSystemStore = create<SaveSystemState>((set, get) => {
  const opened = latest();
  /** The system the dialog is for, by the id every edit since has left it. */
  let followed: TrackedSystem = { id: null };
  let unfollow = () => undefined as void;

  function follow(system: number) {
    unfollow();
    const closed = new Promise<void>((resolve) => (unfollow = resolve));
    void withTrackedSystem(system, (tracked) => {
      followed = tracked;
      return closed;
    });
  }

  /** The id the system has once the edits on their way have landed; null where it is gone. */
  async function settled(): Promise<number | null> {
    if (followed.id === null) return null;
    return (await settledSystems([followed.id]))?.[0] ?? null;
  }

  async function preview(system: number): Promise<Kept> {
    const [preview, details] = await Promise.all([
      ipc.previewSavedSystem(system),
      ipc.getSystemDetails([system]),
    ]);
    const { planetClasses } = useGameDataStore.getState();
    const own = details.find(({ id }) => id === system);
    return { ...preview, moons: own === undefined ? 0 : keptMoons(own, planetClasses) };
  }

  async function read() {
    const mine = opened.next();
    const listed = useSavedSystemsStore.getState().read();
    const system = await settled();
    if (!opened.is(mine)) return;
    if (system === null) {
      get().cancel();
      return;
    }
    let kept: Read<Kept>;
    try {
      kept = ready(await preview(system));
    } catch (e) {
      kept = failed(ipc.errorMessage(e));
    }
    await listed;
    const taken = valueOf(useSavedSystemsStore.getState().list)?.systems ?? [];
    const own = valueOf(kept);
    const names = [...(own === null ? [] : [own]), ...taken].map(({ name }) => name);
    // Named first, so the dialog doesn't open on a key or miss that a name is taken.
    await useGameDataStore.getState().fetchNames(savedNameKeys(names));
    if (opened.is(mine)) set({ kept });
  }

  return {
    ...CLOSED,

    openFor(system) {
      set({ ...CLOSED, system });
      follow(system);
      void read();
    },

    cancel() {
      if (get().system === null) return;
      opened.next();
      unfollow();
      set(CLOSED);
    },

    setName(name) {
      set({ name, failed: null });
    },

    async save(replace) {
      const { saving, name } = get();
      const kept = valueOf(get().kept);
      if (saving || kept === null) return;
      const mine = opened.current();
      const names = () => useGameDataStore.getState().names;
      const typed = name?.trim() ?? null;
      const unchanged = typed === null || typed === savedName(names(), kept.name);
      set({ saving: true, failed: null });
      const system = await settled();
      if (!opened.is(mine)) return;
      if (system === null) {
        get().cancel();
        return;
      }
      try {
        const saved = await ipc.saveSystem(system, unchanged ? null : typed, replace ?? null);
        useFileSessionStore
          .getState()
          .setNotice(t("status.saved_system.saved", { name: savedName(names(), saved.name) }));
        if (opened.is(mine)) get().cancel();
        if (replace !== undefined) useAddSystemStore.getState().noteSaved(replace);
      } catch (e) {
        if (opened.is(mine)) set({ saving: false, failed: ipc.errorMessage(e) });
      }
      // After a refusal too: the system to replace may be gone.
      await useSavedSystemsStore.getState().read();
    },
  };
});
