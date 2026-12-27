/** Adding systems to the open document, and changing the ones added this session. */
import * as ipc from "../../api/ipc";
import type { SaveMeta } from "../../generated/SaveMeta";
import type { SystemNode } from "../../generated/SystemNode";
import type { SystemPick } from "../../generated/SystemPick";
import { addSystemRefusal, type AddRefusal } from "../../lib/addSystem";
import { newSeed } from "../../lib/random";
import { enabledScriptFor, nextSystemId } from "../../lib/scenario/paint";
import type { NewSystems } from "../../lib/specialPicks";
import {
  applyOp,
  nearestSystem,
  runEdit,
  selectAdded,
  systems,
  withTrackedSystem,
  type EditShown,
} from "./editorEdits";
import { canEdit, getPaintLayer, useCanEdit, useFileSessionStore } from "../fileSessionStore";
import { systemNameOf, useGalaxyStore, type Systems } from "../galaxyStore";
import { useGameDataStore } from "../gameDataStore";
import { specialLinksNow } from "../galaxy/specialLinks";
import { joinedOp } from "./joinedOp";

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

/** What goes with an edit adding a system at a spot: the spot's refusal, and the system it adds selected. */
function spot(x: number, y: number): EditShown {
  return { refusal: addSystemRefusalAt(x, y)?.reason ?? null, select: selectAdded(x, y) };
}

/**
 * Adds a system at a world point, with the initializer it spawns from, and selects it. With
 * `join`, it and its copies are joined to the systems near them.
 */
export function addSystemAt(
  x: number,
  y: number,
  initializer: string | null = null,
  spawnWeight: number | null = null,
  join = false,
): Promise<boolean> {
  // Under the Paint a Galaxy profile the weight is the site's script, keyed to the id the core will give.
  const paint = getPaintLayer() && spawnWeight !== null;
  return applyOp(
    () =>
      joinedOp(
        {
          type: "AddSystem",
          system: null,
          x,
          y,
          name: null,
          initializer,
          spawn_weight: paint ? null : spawnWeight,
          spawn_script: paint ? enabledScriptFor(nextSystemId(systems().values())) : null,
        },
        join,
      ),
    { select: selectAdded(x, y) },
  );
}

/**
 * Rolls a system at a world point of the open save, around `starClass` when given, in one edit,
 * and selects it. A spot the core would refuse is reported without asking it.
 */
export async function addRandomSystemAt(
  x: number,
  y: number,
  starClass: string | null = null,
): Promise<boolean> {
  const pick: SystemPick =
    starClass === null ? { kind: "random" } : { kind: "class", star_class: starClass };
  return addRolledSystemAt(newSeed(), x, y, pick, false);
}

/**
 * Rolls the system of `pick` from `seed` at a world point of the open save, joined to the systems
 * near it when `join`, as `addRandomSystemAt` does.
 */
export async function addRolledSystemAt(
  seed: number,
  x: number,
  y: number,
  pick: SystemPick,
  join: boolean,
): Promise<boolean> {
  const added = await runEdit(
    () => ipc.addRandomSystem(seed, x, y, pick, linksAt(x, y, join)),
    spot(x, y),
  );
  return added !== null;
}

/**
 * Builds a system of `built`'s stars at a world point of the open save in one edit, joined to the
 * systems near it when `join`, and selects it, as `addRandomSystemAt` does.
 */
export async function addBuiltSystemAt(
  x: number,
  y: number,
  built: ipc.BuiltStars,
  join: boolean,
): Promise<boolean> {
  const added = await runEdit(
    () => ipc.addBuiltSystem(newSeed(), x, y, built, linksAt(x, y, join)),
    spot(x, y),
  );
  return added !== null;
}

/**
 * Builds a system of the special layout `layout` from `seed` at a world point of the open document
 * in one edit, with its anomalies and dig sites when `extras`, joined to the systems near it when
 * `join`, and selects it, as `addRandomSystemAt` does.
 */
export async function addSpecialSystemAt(
  seed: number,
  x: number,
  y: number,
  layout: string,
  extras: boolean,
  join: boolean,
): Promise<boolean> {
  const added = await runEdit(
    () => ipc.addSpecialSystem(seed, x, y, layout, extras, linksAt(x, y, join)),
    spot(x, y),
  );
  return added !== null;
}

/**
 * Adds the Special menu's cluster `cluster` with its home at a world point of the open document,
 * as rolled from `seed`, in one edit, and selects its home, as `addSpecialSystemAt` does. With
 * `join`, the cluster as rolled, its systems are joined to the systems near them.
 */
export async function addSpecialClusterAt(
  seed: number,
  x: number,
  y: number,
  cluster: string,
  extras: boolean,
  join: NewSystems | null,
): Promise<boolean> {
  const added = await runEdit(
    () => ipc.addSpecialCluster(seed, x, y, cluster, extras, specialLinksNow(join)),
    spot(x, y),
  );
  return added !== null;
}

/**
 * Sends an edit of system `id`, whose id is followed through the edits queued before it. The edit
 * reads the system through `now` when its turn comes, which is null once it is no longer an added one.
 */
function onAdded(
  id: number,
  send: (now: () => SystemNode | null) => Promise<boolean>,
): Promise<boolean> {
  return withTrackedSystem(id, (tracked) =>
    send(() => {
      const system = tracked.id === null ? undefined : systems().get(tracked.id);
      return system?.added ? system : null;
    }),
  );
}

/** Builds a system added this session again in place as `pick` says. */
export function rebuildSystem(id: number, pick: SystemPick): Promise<boolean> {
  return onAdded(id, async (now) => {
    const rebuilt = await runEdit(async () => {
      const system = now();
      return system && ipc.rerollSystem(system.id, newSeed(), pick);
    });
    return rebuilt !== null;
  });
}

/**
 * Rolls a system added this session again in place: around `starClass`, a random class for
 * null. Left out, it is built again as it was built, which the core reads when the edit runs.
 */
export function rerollSystem(id: number, starClass?: string | null): Promise<boolean> {
  return rebuildSystem(id, rerollPick(starClass));
}

/** Renames a system added this session; a blank name sends nothing. */
export async function renameAddedSystem(id: number, name: string): Promise<boolean> {
  const text = name.trim();
  if (text === "") return false;
  return onAdded(id, (now) =>
    applyOp(() => {
      const system = now();
      return system && { type: "RenameSystem", system: system.id, name: text };
    }),
  );
}
