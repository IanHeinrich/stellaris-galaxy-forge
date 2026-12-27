/** Adding systems to the open document, and changing the ones added this session. */
import * as ipc from "../../api/ipc";
import type { SaveMeta } from "../../generated/SaveMeta";
import type { SystemNode } from "../../generated/SystemNode";
import type { SystemPick } from "../../generated/SystemPick";
import { addSystemRefusal, type AddRefusal } from "../../lib/addSystem";
import type { Pair } from "../../lib/geometry/pairs";
import type { Pt } from "../../lib/geometry/pt";
import { SegmentIndex } from "../../lib/geometry/segments";
import type { Symmetry } from "../../lib/geometry/symmetry";
import { insideExtent } from "../../lib/guides";
import { msg, t } from "../../lib/i18n/index";
import { blockerWithin } from "../../lib/placement/ground";
import { provisionalId } from "../../lib/placement/lanes";
import { placementBounds, type PlacementBounds } from "../../lib/placement/rules";
import { symmetricCopies } from "../../lib/placement/symmetricCopies";
import { newSeed } from "../../lib/random";
import type { SpatialGrid } from "../../lib/spatialGrid";
import { enabledScriptFor, nextSystemId } from "../../lib/scenario/paint";
import type { NewSystems } from "../../lib/specialPicks";
import {
  applyOp,
  applyWidened,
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
import { useToolStore } from "../toolStore";
import { joinedOp } from "./joinedOp";
import { rolledArgs } from "./placeSystems";
import { placementBoundsNow } from "./toolStore.shape";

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

/** Where a system goes under the global symmetry, and how many of its copies had no room. */
interface Repeats {
  points: Pt[];
  leftOut: number;
}

/**
 * Where a new system at (x, y) goes under `symmetry`: there first, then at each image a shape
 * could place a point at, inside the edge and clear of every other system by the gap.
 */
function repeatedAt(
  x: number,
  y: number,
  symmetry: Symmetry,
  grid: SpatialGrid | null,
  { edge, gap }: PlacementBounds,
): Repeats {
  const [asked, ...images] = symmetricCopies([{ x, y }], symmetry, grid ?? undefined).points;
  const placed = [asked];
  for (const p of images) {
    if (edge !== null && !insideExtent(edge, p)) continue;
    if (grid !== null && blockerWithin(grid, p, gap) !== null) continue;
    if (placed.some((q) => Math.hypot(p.x - q.x, p.y - q.y) < gap)) continue;
    placed.push(p);
  }
  return { points: placed, leftOut: 1 + images.length - placed.length };
}

/** What the global symmetry makes of a system added at (x, y): how many, itself included. */
export function useRepeats(x: number, y: number): { placed: number; leftOut: number } {
  const symmetry = useToolStore((s) => s.symmetry);
  const grid = useGalaxyStore((s) => s.grid);
  const capabilities = useFileSessionStore((s) => s.capabilities);
  const radius = useGalaxyStore((s) => s.galaxy?.galaxy_radius ?? 0);
  const bounds = placementBounds(capabilities, radius);
  const { points, leftOut } = repeatedAt(x, y, symmetry, grid, bounds);
  return { placed: points.length, leftOut };
}

/** `repeatedAt` as the open document and the tools stand. */
function repeatedNow(x: number, y: number): Repeats {
  const { grid } = useGalaxyStore.getState();
  return repeatedAt(x, y, useToolStore.getState().symmetry, grid, placementBoundsNow());
}

/**
 * The lanes joining each of `points`, new systems, to the systems near it as `linksAt` joins one
 * alone; one that would cross a lane of a point before it is left out.
 */
function linksOfEach(points: readonly Pt[]): Pair[] {
  const laid = new SegmentIndex();
  return points.flatMap((p, i) => {
    const links = linksAt(p.x, p.y, true).filter((id) => !laid.crosses(p, systems().get(id)!));
    for (const id of links) laid.add(p, systems().get(id)!);
    return links.map((id): Pair => [provisionalId(i), id]);
  });
}

/**
 * What adds a system of `pick` at each of `points`, a place and its images under the global
 * symmetry, each from its own roll of `seed`; null for a place alone.
 */
function repeatedAdd(
  seed: number,
  points: readonly Pt[],
  pick: SystemPick,
  join: boolean,
): ipc.RandomSystems | null {
  if (points.length === 1) return null;
  const pairs = join ? linksOfEach(points) : [];
  const edit = msg("ops.added", { what: msg("counts.system", { n: points.length }) });
  const lanes = msg("counts.lane", { n: pairs.length });
  const description = pairs.length === 0 ? edit : msg("ops.and_lanes", { edit, lanes });
  return rolledArgs({ points, pairs }, () => pick, seed, description);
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
 * Adds a system of `pick`, or of the stars `built`, at a world point of the open save and its
 * images under the global symmetry in one edit, and says so when some had no room.
 */
async function addRepeated(
  seed: number,
  x: number,
  y: number,
  pick: SystemPick,
  join: boolean,
  built: ipc.BuiltStars | null = null,
): Promise<boolean> {
  let leftOut = 0;
  const added = await runEdit(
    () => {
      const repeats = repeatedNow(x, y);
      leftOut = repeats.leftOut;
      const repeated = repeatedAdd(seed, repeats.points, pick, join);
      if (repeated !== null) return ipc.addRandomSystems(repeated);
      const links = linksAt(x, y, join);
      return built === null
        ? ipc.addRandomSystem(seed, x, y, pick, links)
        : ipc.addBuiltSystem(seed, x, y, built, links);
    },
    {
      ...spot(x, y),
      notice: () =>
        leftOut === 0 ? null : t("fields.add_system.symmetry_left_out", { n: leftOut }),
    },
  );
  return added !== null;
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
  return applyWidened(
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
 * repeated under the global symmetry, and selects it. A spot the core would refuse is reported
 * without asking it.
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
  return addRepeated(seed, x, y, pick, join);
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
  const { layout, stars, starClass, planets } = built;
  const pick: SystemPick = { kind: "built", layout, stars, star_class: starClass, planets };
  return addRepeated(newSeed(), x, y, pick, join, built);
}

/**
 * Builds a system of the special layout `layout` from `seed` at a world point of the open document
 * in one edit, with its anomalies and dig sites when `extras`, joined to the systems near it when
 * `join`, and selects it. It goes in once, whatever the global symmetry.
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
 * `join`, the cluster as rolled, its systems are joined to the systems near them. It goes in
 * once, whatever the global symmetry.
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
