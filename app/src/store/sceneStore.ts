import { create } from "zustand";
import { documentCapabilities, type CapabilitySource } from "../lib/capabilities";
import { renumberedId, type Renumbering } from "../lib/renumber";
import { barModeOf, type BarMode } from "../lib/visual/barMode";
import { bodyName } from "../lib/details/labels";
import { useDetailsStore } from "./detailsStore";
import { useFileSessionStore } from "./fileSessionStore";
import { useGalaxyStore } from "./galaxyStore";
import { useGameDataStore } from "./gameDataStore";
import type { FleetSummary } from "../generated/FleetSummary";
import { standsAlone } from "../lib/details/fleets";
import { entityName } from "../lib/names";
import { bodyEntry, fleetEntry, useInspectorStore } from "./inspectorStore";

/** What a system's view selects one or several of: its bodies or its fleets, never both at once. */
export type PickedKind = "body" | "fleet";

/**
 * The bodies or the fleets selected in one system's view, in the order they were picked. A
 * selection of one is always the one whose page the inspector shows in the system view.
 */
export interface BodySelection {
  system: number;
  ids: readonly number[];
}

/** What the map shows: the whole galaxy, or one system's bodies. */
export type Scene = { kind: "galaxy" } | { kind: "system"; id: number };

export const GALAXY_SCENE: Scene = { kind: "galaxy" };

export interface SceneState {
  scene: Scene;
  /**
   * Counts the systems entered, so a follower can tell entering a system from an edit
   * renumbering the one shown.
   */
  visit: number;
  /** Which roll of a scenario system's initializer the system view draws; 0 on entering one. */
  roll: number;
  /** Draws the scenario system shown as another roll of its initializer. */
  rollAgain(): void;
  /** The body a panel's link names while the pointer is on the link; the system view brightens it. */
  linkedBody: number | null;
  setLinkedBody(id: number | null): void;
  /**
   * The bodies a drag keeps about what they orbit, by id: a view setting of the open document,
   * never an edit. Opening or closing a document, or an edit that renumbers systems, drops them,
   * and `bindStores` drops one once the details that held its body refresh without it.
   */
  lockedBodies: ReadonlySet<number>;
  lockBody(id: number): void;
  unlockBody(id: number): void;
  clearLocks(): void;
  /** The fleets drawn one by one where they would share a count: those of the count last clicked. */
  spreadFleets: readonly number[];
  spreadOut(fleets: readonly number[]): void;
  /** The body the system view last asked to be centred on; the nonce tells one ask from the next. */
  bodyFocus: { id: number; nonce: number } | null;
  /** Centres the system view on body `id` of the system shown, once its layout places it. */
  focusBody(id: number): void;
  /** Shows system `id`; `bindStores` selects it and clears the galaxy's tool, menu and overlays. */
  enterSystem(id: number): void;
  /** Back to the galaxy, leaving the inspector as it is; `backToGalaxy` is the user's way out. */
  exitScene(): void;
  /** Follows an edit that renumbered the system shown; one it removed leaves the scene. */
  renumber(pairs: Renumbering): void;
  /** The bodies selected in the system view; null with none. */
  bodySelection: BodySelection | null;
  /** The fleets selected in the system view; null with none, as while bodies are. */
  fleetSelection: BodySelection | null;
  /** Selects `ids` of `system`, or nothing; the caller opens any page. */
  selectBodies(selection: BodySelection | null): void;
  /** Selects body `id` of `system` alone; the caller opens its page. */
  selectBody(system: number, id: number): void;
  /** Selects body `id` of `system` alone, with its page open. */
  showBody(system: number, id: number): void;
  /**
   * Shows system `system` centred on its body `id`, selected alone with its page open. The page
   * opens above the system's own, which the inspector would otherwise restart on as the selection
   * follows. On the system already shown it only selects and centres the body, keeping the roll.
   */
  goToBody(system: number, id: number): void;
  /** Shows system `system` with the page of its fleet `id`, named `label`, open above the system's own. */
  goToFleet(system: number, id: number, label: string): void;
  /**
   * Adds body `id` to the selection, or takes it out. A body of another system starts a new
   * selection, and so does any toggle on a document whose planets cannot move. When one body is
   * left it opens that body's page and returns its id; when none is, the inspector goes back to
   * the system.
   */
  toggleBody(system: number, id: number): number | null;
  /** Selects fleets of one system, with the caller opening any page. */
  selectFleets(selection: BodySelection): void;
  /** Adds `ids` to the selected fleets, or takes them out when all are in, as `toggleBody` does; they stay spread. */
  toggleFleets(system: number, ids: readonly number[]): void;
  /** Shows system `system` with its fleets `ids` selected. */
  goToFleets(system: number, ids: readonly number[]): void;
  /** Selects no body and no fleet. */
  clearPicked(): void;
  /** Keeps only the selected things of `kind` that `present` says are still in the selection's system. */
  keepPicked(kind: PickedKind, present: (id: number) => boolean): void;
  /** Makes a selection of one or none the body or fleet whose page the inspector shows, if any. */
  followInspector(): void;
}

/** The state's field that holds the selection of each kind, and what lets several be selected. */
const PICKED = {
  body: { field: "bodySelection", several: "planet_moves" },
  fleet: { field: "fleetSelection", several: "edit_fleets" },
} as const;

/** The bodies or the fleets selected in the system view; null with neither. */
export function pickedIn(
  state: Pick<SceneState, "bodySelection" | "fleetSelection">,
): BodySelection | null {
  return state.bodySelection ?? state.fleetSelection;
}

/** The body or fleet of the system shown whose page is on top of the inspector, or null. */
function inspected(): { kind: PickedKind; system: number; id: number } | null {
  const shown = sceneSystem();
  if (shown === null) return null;
  const { stack } = useInspectorStore.getState();
  const { ref } = stack[stack.length - 1];
  if (ref.kind === "body" && ref.system === shown)
    return { kind: "body", system: shown, id: ref.id };
  if (ref.kind !== "fleet" || fleetOf(shown, ref.id) === undefined) return null;
  return { kind: "fleet", system: shown, id: ref.id };
}

/** Fleet `id` of `system`, as its read details list it, where it is no station. */
function fleetOf(system: number, id: number): FleetSummary | undefined {
  const fleets = useDetailsStore.getState().details.get(system)?.fleets_present;
  return fleets?.find((f) => f.id === id && standsAlone(f));
}

/** Opens the page of fleet `id` of `system` above the system's. */
function openFleetPage(system: number, id: number): void {
  const fleet = fleetOf(system, id);
  const label = fleet ? entityName("fleet", fleet) : `#${id}`;
  useInspectorStore.getState().openFromMap(fleetEntry(id, label));
}

/** Opens the page of body `id` of `system` above the system's, named as its read details name it. */
function openBodyPage(system: number, id: number): void {
  const planet = useDetailsStore
    .getState()
    .details.get(system)
    ?.planets.find((p) => p.id === id);
  const label = planet ? bodyName(planet, useGameDataStore.getState().names) : `#${id}`;
  useInspectorStore.getState().openFromMap(bodyEntry(system, id, label));
}

/** The system the map shows, or null while it shows the galaxy. */
export function sceneSystem(): number | null {
  return shownSystem(useSceneStore.getState());
}

function shownSystem({ scene }: Pick<SceneState, "scene">): number | null {
  return scene.kind === "system" ? scene.id : null;
}

/** The system the map shows, as a component reads it. */
export function useSceneSystem(): number | null {
  return useSceneStore(shownSystem);
}

/** Whether the system view shows system `system` with its body `id` selected alone. */
export function useBodyShown(system: number, id: number): boolean {
  return useSceneStore((s) => {
    const selection = s.bodySelection;
    return (
      shownSystem(s) === system &&
      selection?.system === system &&
      selection.ids.length === 1 &&
      selection.ids[0] === id
    );
  });
}

/** The bar the chrome shows now, for the commands that run outside React. */
export function currentBarMode(): BarMode {
  return barModeOf(useFileSessionStore.getState().kind, sceneSystem() !== null);
}

/** The bar the chrome shows, as a component reads it. */
export function useBarMode(): BarMode {
  const kind = useFileSessionStore((s) => s.kind);
  const inSystem = useSceneSystem() !== null;
  return barModeOf(kind, inSystem);
}

/** Whether the document draws its systems as rolls of their initializers: it has no bodies of its own. */
function rollsSystems(session: CapabilitySource): boolean {
  return documentCapabilities(session).rolled_layout;
}

/** Whether Roll again has anything to do: a rolled system is shown. */
function canRollAgain(): boolean {
  return sceneSystem() !== null && rollsSystems(useFileSessionStore.getState());
}

/** Whether Roll again has anything to do, as a component reads it. */
export function useCanRollAgain(): boolean {
  const inSystem = useSceneSystem() !== null;
  const rolled = useFileSessionStore(rollsSystems);
  return inSystem && rolled;
}

/** Whether the enter routes offer a system scene: on any open document, save or scenario. */
export function canEnterSystem(): boolean {
  return useFileSessionStore.getState().status === "ready";
}

/** Shows `system` in the system view, with its page at the inspector's root; false where it can't. */
function goToSystem(system: number): boolean {
  if (sceneSystem() === system) return true;
  useSceneStore.getState().enterSystem(system);
  if (sceneSystem() !== system) return false;
  const label = useGalaxyStore.getState().systemName(system);
  useInspectorStore.getState().setRoot({ ref: { kind: "system", id: system }, label });
  return true;
}

const NONE_SPREAD: readonly number[] = [];
const NO_LOCKS: ReadonlySet<number> = new Set();

export const useSceneStore = create<SceneState>((set, get) => ({
  scene: GALAXY_SCENE,
  visit: 0,
  roll: 0,
  linkedBody: null,
  lockedBodies: NO_LOCKS,
  spreadFleets: NONE_SPREAD,
  bodyFocus: null,

  rollAgain() {
    if (!canRollAgain()) return;
    set({ roll: get().roll + 1 });
  },

  setLinkedBody(id) {
    if (get().linkedBody !== id) set({ linkedBody: id });
  },

  lockBody(id) {
    const { lockedBodies } = get();
    if (!lockedBodies.has(id)) set({ lockedBodies: new Set([...lockedBodies, id]) });
  },

  unlockBody(id) {
    const { lockedBodies } = get();
    if (!lockedBodies.has(id)) return;
    const next = new Set(lockedBodies);
    next.delete(id);
    set({ lockedBodies: next });
  },

  clearLocks() {
    if (get().lockedBodies.size > 0) set({ lockedBodies: NO_LOCKS });
  },

  spreadOut(fleets) {
    set({ spreadFleets: fleets.length > 0 ? fleets : NONE_SPREAD });
  },

  focusBody(id) {
    set({ bodyFocus: { id, nonce: (get().bodyFocus?.nonce ?? 0) + 1 } });
  },

  enterSystem(id) {
    if (!useGalaxyStore.getState().systems.has(id)) return;
    set({
      scene: { kind: "system", id },
      visit: get().visit + 1,
      roll: 0,
      linkedBody: null,
      spreadFleets: NONE_SPREAD,
    });
  },

  exitScene() {
    if (get().scene.kind === "galaxy") return;
    set({ scene: GALAXY_SCENE, roll: 0, linkedBody: null, spreadFleets: NONE_SPREAD });
  },

  renumber(pairs) {
    if (pairs.length > 0) get().clearLocks();
    const { scene } = get();
    if (scene.kind !== "system") return;
    const id = renumberedId(pairs, scene.id);
    if (id === scene.id) return;
    if (id === null) get().exitScene();
    else set({ scene: { kind: "system", id } });
  },

  bodySelection: null,
  fleetSelection: null,

  selectBodies(selection) {
    set({ bodySelection: selection, fleetSelection: null });
  },

  selectBody(system, id) {
    get().selectBodies({ system, ids: [id] });
  },

  showBody(system, id) {
    get().selectBody(system, id);
    openBodyPage(system, id);
  },

  goToBody(system, id) {
    if (!goToSystem(system)) return;
    get().showBody(system, id);
    get().focusBody(id);
  },

  goToFleet(system, id, label) {
    if (goToSystem(system)) useInspectorStore.getState().openFromMap(fleetEntry(id, label));
  },

  toggleBody(system, id) {
    const ids = toggled("body", system, [id]);
    return ids.length === 1 ? ids[0] : null;
  },

  selectFleets(selection) {
    set({ bodySelection: null, fleetSelection: selection });
  },

  toggleFleets(system, ids) {
    get().spreadOut([...new Set([...get().spreadFleets, ...ids])]);
    toggled("fleet", system, ids);
  },

  goToFleets(system, ids) {
    if (!goToSystem(system)) return;
    get().selectFleets({ system, ids });
    get().spreadOut(ids);
  },

  clearPicked() {
    if (pickedIn(get()) !== null) get().selectBodies(null);
  },

  keepPicked(kind, present) {
    const selection = get()[PICKED[kind].field];
    if (selection === null) return;
    const ids = selection.ids.filter(present);
    if (ids.length === selection.ids.length) return;
    pick(kind, ids.length > 1 ? { system: selection.system, ids } : null);
    get().followInspector();
  },

  followInspector() {
    const selection = pickedIn(get());
    if (selection !== null && selection.ids.length > 1) return;
    const shown = inspected();
    if (shown === null) {
      get().clearPicked();
      return;
    }
    const held = get()[PICKED[shown.kind].field];
    if (held?.system === shown.system && held.ids[0] === shown.id) return;
    pick(shown.kind, { system: shown.system, ids: [shown.id] });
  },
}));

/** Selects `selection` of `kind`, or nothing. */
function pick(kind: PickedKind, selection: BodySelection | null): void {
  const { selectBodies, selectFleets } = useSceneStore.getState();
  if (kind === "fleet" && selection !== null) selectFleets(selection);
  else selectBodies(selection);
}

/**
 * Adds `ids` of `kind` to the selection, or takes them out when it holds them all, and answers
 * what is then selected. One left opens its page, and none takes the inspector back to the system.
 */
function toggled(kind: PickedKind, system: number, ids: readonly number[]): readonly number[] {
  const { field, several } = PICKED[kind];
  const selection = useSceneStore.getState()[field];
  const adds =
    selection?.system === system && documentCapabilities(useFileSessionStore.getState())[several];
  const held = adds ? selection.ids : [];
  const next = ids.every((id) => held.includes(id))
    ? held.filter((id) => !ids.includes(id))
    : [...held, ...ids.filter((id) => !held.includes(id))];
  pick(kind, next.length === 0 ? null : { system, ids: next });
  if (next.length === 0) useInspectorStore.getState().popTo(0);
  if (next.length === 1) (kind === "body" ? openBodyPage : openFleetPage)(system, next[0]);
  return next;
}
