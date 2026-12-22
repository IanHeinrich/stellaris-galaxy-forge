import type { StoreApi } from "zustand";
import * as ipc from "../api/ipc";
import type { EditResult } from "../generated/EditResult";
import type { LeaderView } from "../generated/LeaderView";
import type { SaveMeta } from "../generated/SaveMeta";
import type { SystemPick } from "../generated/SystemPick";
import { BODIES_NEED_GAME_DATA } from "../lib/addBody";
import { addSystemRefusal, type AddRefusal } from "../lib/addSystem";
import { t } from "../lib/i18n";
import { newSeed } from "../lib/random";
import {
  nearestSystem,
  refuseOr,
  runAdd,
  runAnswered,
  systems,
  withTrackedSystem,
  type RunEdit,
  type TrackedSystem,
} from "./editorEdits";
import type { EditorState } from "./editorStore";
import { canEdit, useCanEdit, useFileSessionStore } from "./fileSessionStore";
import { systemNameOf, useGalaxyStore, type Systems } from "./galaxyStore";
import { useGameDataStore } from "./gameDataStore";
import { useSceneStore } from "./sceneStore";
import { specialLinksNow } from "./specialLinks";

type AddSystemActions = Pick<
  EditorState,
  | "addRandomSystemAt"
  | "addRandomStarsAt"
  | "addBuiltSystemAt"
  | "addSpecialSystemAt"
  | "addSpecialClusterAt"
  | "addBodyAt"
  | "addAmbientObject"
  | "addMegastructure"
  | "addHabitat"
  | "addRingWorld"
  | "addLeader"
  | "addParagon"
  | "rerollSystem"
  | "rebuildSystem"
  | "renameAddedSystem"
>;

/**
 * What a refusal at a spot reads: the open save, whether game data is loaded and the galaxy, and
 * whether its systems are statements, which take any spot.
 */
interface RefusalSources {
  statements: boolean;
  meta: SaveMeta | null;
  gameData: boolean;
  systems: Systems;
  names: ReadonlyMap<string, string>;
  radius: number;
}

function refusalFrom(from: RefusalSources, x: number, y: number): AddRefusal | null {
  if (from.statements) return null;
  const near = nearestSystem({ x, y }, from.systems.values());
  return addSystemRefusal({
    meta: from.meta,
    gameData: from.gameData,
    radius: from.radius,
    x,
    y,
    nearest: near && {
      name: systemNameOf(from.systems, from.names, near.id),
      distance: Math.hypot(near.x - x, near.y - y),
    },
  });
}

/** Why a rolled system cannot go at a world point of the open document, or null when it can. */
export function addSystemRefusalAt(x: number, y: number): AddRefusal | null {
  const galaxy = useGalaxyStore.getState();
  const data = useGameDataStore.getState();
  return refusalFrom(
    {
      statements: canEdit("create_systems"),
      meta: useFileSessionStore.getState().meta,
      gameData: data.status === "ready",
      systems: galaxy.systems,
      names: data.names,
      radius: galaxy.galaxy?.galaxy_radius ?? 0,
    },
    x,
    y,
  );
}

/** `addSystemRefusalAt`, re-rendered whenever what it reads changes. */
export function useAddSystemRefusal(x: number, y: number): AddRefusal | null {
  const statements = useCanEdit("create_systems");
  const meta = useFileSessionStore((s) => s.meta);
  const gameData = useGameDataStore((s) => s.status === "ready");
  const names = useGameDataStore((s) => s.names);
  const systems = useGalaxyStore((s) => s.systems);
  const radius = useGalaxyStore((s) => s.galaxy?.galaxy_radius ?? 0);
  return refusalFrom({ statements, meta, gameData, systems, names, radius }, x, y);
}

/** The existing systems a new system at (x, y) is joined to as the galaxy stands, or none without `join`. */
function linksAt(x: number, y: number, join: boolean): number[] {
  const here = { places: [{ x, y, star_class: null, refused: null }], lanes: [] };
  return specialLinksNow(join ? here : null).map(([, system]) => system);
}

/** What a reroll around `starClass` asks for: a random class for null, the system as it is built when left out. */
function rerollPick(starClass: string | null | undefined): SystemPick {
  if (starClass === null) return { kind: "random" };
  if (starClass === undefined) return { kind: "same" };
  return { kind: "class", star_class: starClass };
}

/** The system a queued edit was asked about, as it stands when the edit runs, if it is still an added one. */
function addedNow(tracked: TrackedSystem) {
  const system = tracked.id === null ? undefined : systems().get(tracked.id);
  return system?.added ? system : undefined;
}

/** The leader `edit` added as `leader` says, by the id it gave them. */
function leaderIn(
  edit: EditResult,
  { name }: Pick<LeaderView, "name">,
): Pick<LeaderView, "id" | "name"> | null {
  const addr = edit.touched_entities.find(({ kind }) => kind === "leader");
  return addr === undefined ? null : { id: addr.id, name };
}

export function addSystemActions(
  _set: StoreApi<EditorState>["setState"],
  get: StoreApi<EditorState>["getState"],
  runEdit: RunEdit,
): AddSystemActions {
  /** Adds the system `edit` asks the core for at the spot, and selects it, unless the spot is refused. */
  function addAt(x: number, y: number, edit: () => Promise<EditResult>): Promise<boolean> {
    return refuseOr(addSystemRefusalAt(x, y)?.reason ?? null, async () => {
      const outcome = await runAdd(runEdit, x, y, edit);
      if (outcome === null) return false;
      if (outcome.added) await get().select(outcome.added.id);
      return true;
    });
  }

  return {
    addRandomSystemAt(x, y, starClass = null) {
      const pick: SystemPick =
        starClass === null ? { kind: "random" } : { kind: "class", star_class: starClass };
      return addAt(x, y, () => ipc.addRandomSystem(newSeed(), x, y, pick));
    },

    addRandomStarsAt(x, y, count) {
      return addAt(x, y, () => ipc.addRandomSystem(newSeed(), x, y, { kind: "stars", count }));
    },

    addBuiltSystemAt(x, y, built, join) {
      return addAt(x, y, () => ipc.addBuiltSystem(newSeed(), x, y, built, linksAt(x, y, join)));
    },

    addSpecialSystemAt(x, y, layout, extras, join) {
      return addAt(x, y, () =>
        ipc.addSpecialSystem(newSeed(), x, y, layout, extras, linksAt(x, y, join)),
      );
    },

    addSpecialClusterAt(seed, x, y, cluster, extras, join) {
      return addAt(x, y, () =>
        ipc.addSpecialCluster(seed, x, y, cluster, extras, specialLinksNow(join)),
      );
    },

    addBodyAt(system, at, parent = null, planetClass = null) {
      const gameData = useGameDataStore.getState().status === "ready";
      return refuseOr(gameData ? null : t(BODIES_NEED_GAME_DATA), async () => {
        const added = await runAnswered(runEdit, () =>
          ipc.addBody(system, parent, planetClass, null, at.radius, at.angle, newSeed()),
        );
        if (added === null || added.planets.length === 0) return false;
        useSceneStore.getState().showBody(system, added.planets[0]);
        return true;
      });
    },

    async addAmbientObject(system, kind, at) {
      const added = await runAnswered(runEdit, () => {
        const { x, y } = at();
        return ipc.addAmbientObject(system, kind, x, y);
      });
      return added?.ambient_objects[0] ?? null;
    },

    addMegastructure(system, kind, at, keepPlanet, moons) {
      return runAnswered(runEdit, () => ipc.addMegastructure(system, kind, at, keepPlanet, moons));
    },

    addHabitat(system, body, kind) {
      return runAnswered(runEdit, () => ipc.addHabitat(system, body, kind));
    },

    addRingWorld(system, kind, stages, clear) {
      return runAnswered(runEdit, () => ipc.addRingWorld(system, kind, [...stages], clear));
    },

    async addLeader(country, leaderClass) {
      const added = await runAnswered(runEdit, async () => {
        const leader = await ipc.rollNewLeader(country, leaderClass, newSeed());
        if (leader === null) throw new Error(t("entity.leader_picker.takes_none"));
        return { leader, edit: await ipc.applyOp({ type: "AddLeader", country, leader }) };
      });
      return added && leaderIn(added.edit, added.leader);
    },

    async addParagon(country, paragon) {
      const edit = await runEdit(() => ipc.applyOp({ type: "AddParagon", country, paragon }));
      return edit && leaderIn(edit, paragon);
    },

    rerollSystem(id, starClass) {
      return withTrackedSystem(id, async (tracked) => {
        const result = await runEdit(async () => {
          const system = addedNow(tracked);
          if (!system) return null;
          return ipc.rerollSystem(system.id, newSeed(), rerollPick(starClass));
        });
        return result !== null;
      });
    },

    rebuildSystem(id, pick) {
      return withTrackedSystem(id, async (tracked) => {
        const result = await runEdit(async () => {
          const system = addedNow(tracked);
          if (!system) return null;
          return ipc.rerollSystem(system.id, newSeed(), pick);
        });
        return result !== null;
      });
    },

    async renameAddedSystem(id, name) {
      const text = name.trim();
      if (text === "") return false;
      return withTrackedSystem(id, async (tracked) => {
        const result = await runEdit(async () => {
          const system = addedNow(tracked);
          if (!system) return null;
          return ipc.applyOp({ type: "RenameSystem", system: system.id, name: text });
        });
        return result !== null;
      });
    },
  };
}
