import type { StoreApi } from "zustand";
import * as ipc from "../api/ipc";
import type { KindCount } from "../generated/KindCount";
import type { ScenarioBypasses } from "../generated/ScenarioBypasses";
import type { ScenarioOwners } from "../generated/ScenarioOwners";
import type { SpecialSystem } from "../generated/SpecialSystem";
import { useDetailsStore } from "./detailsStore";
import type { GameDataState } from "./gameDataStore";
import { noteRead, noteUnread } from "./gameDataStore.changes";
import { countryNames, nameKeys } from "./gameDataStore.names";
import { useGalaxyStore } from "./galaxyStore";
import { latest } from "./reads";
import { useScriptsStore } from "./scriptsStore";

/** What the game data says of the open document: nothing while none is open. */
export const NO_DOCUMENT = {
  special: new Map<number, SpecialSystem>(),
  specialPending: false,
  counts: [] as KindCount[],
  specialWithGameData: false,
  scenarioOwners: null as ScenarioOwners | null,
  scenarioOwnersPending: false,
  scenarioBypasses: null as ScenarioBypasses | null,
};

type DocumentActions = Pick<
  GameDataState,
  "refreshSpecial" | "refreshScenarioOwners" | "onDocumentOpened" | "onDocumentClosed"
>;

/** The latest read of each: an older one landing after it, or after the document closed, is dropped. */
const specialReads = latest();
const ownerReads = latest();

/** The open document's classification: its special systems, and a scenario's scripted owners. */
export function documentActions(
  set: StoreApi<GameDataState>["setState"],
  get: StoreApi<GameDataState>["getState"],
): DocumentActions {
  return {
    async refreshSpecial() {
      if (useGalaxyStore.getState().galaxy === null) return;
      const mine = specialReads.next();
      set({ specialPending: true });
      try {
        const result = await ipc.getSpecialSystems();
        if (!specialReads.is(mine)) return;
        set({
          special: new Map(result.systems.map((s) => [s.id, s])),
          counts: result.counts,
          specialWithGameData: result.with_game_data,
          specialPending: false,
        });
        noteRead("special");
      } catch (e) {
        if (!specialReads.is(mine)) return;
        set({ specialPending: false });
        noteUnread("special", ipc.errorMessage(e));
      }
    },

    async refreshScenarioOwners() {
      if (useGalaxyStore.getState().galaxy === null) return;
      const mine = ownerReads.next();
      set({ scenarioOwnersPending: true });
      try {
        const owners = await ipc.getScenarioOwners();
        if (!ownerReads.is(mine)) return;
        set({ scenarioOwners: owners, scenarioOwnersPending: false });
        const galaxy = useGalaxyStore.getState();
        // A document with no scripted owners, before or now, leaves the galaxy as it found it.
        if (owners !== null || galaxy.scriptedOwners.size > 0) {
          galaxy.setScriptedOwners(
            ownerMap(owners),
            owners?.territories.map((t) => t.country) ?? [],
          );
        }
        const bypasses = await ipc.getScenarioBypasses();
        if (!ownerReads.is(mine)) return;
        set({ scenarioBypasses: bypasses ?? null });
        noteRead("owners");
      } catch (e) {
        if (!ownerReads.is(mine)) return;
        set({ scenarioOwnersPending: false });
        noteUnread("owners", ipc.errorMessage(e));
      }
    },

    async onDocumentOpened() {
      useDetailsStore.getState().clear();
      useScriptsStore.getState().clear();
      void get().refreshSpecial();
      const owners = get().refreshScenarioOwners();
      if (get().status === "ready") {
        void get().fetchNames(nameKeys(get()));
        void get().resolveNames(countryNames());
      }
      await owners.catch(() => undefined);
    },

    onDocumentClosed() {
      useDetailsStore.getState().clear();
      useScriptsStore.getState().clear();
      specialReads.next();
      ownerReads.next();
      set({ ...NO_DOCUMENT });
      for (const part of ["special", "owners", "names"] as const) noteRead(part);
    },
  };
}

/** Each scenario system mapped to the territory country that owns it; empty without scripted owners. */
export function ownerMap(owners: ScenarioOwners | null): Map<number, number> {
  return new Map(owners?.owners.map((o) => [o.system, o.territory]) ?? []);
}
