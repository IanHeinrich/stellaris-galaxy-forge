import { create } from "zustand";
import type { EntityAddr } from "../generated/EntityAddr";
import type { Capabilities } from "../generated/Capabilities";
import type { EntityKind } from "../generated/EntityKind";
import type { MessageRef } from "../generated/MessageRef";
import { NULL_ID } from "../generated/constants";
import { documentCapabilities } from "../lib/capabilities";
import { messageText } from "../lib/i18n";
import { renumberedId, renumberedLane, type Renumbering } from "../lib/renumber";
import { latest } from "./reads";
import { useDetailsStore } from "./detailsStore";
import { useFileSessionStore } from "./fileSessionStore";
import { hasGameData, useGameDataStore } from "./gameDataStore";
import type { CountryPart } from "./empires/countryParts";
import { useLayoutStore, type DockTab } from "./app/layoutStore";
import { freshAnswer, heldPage, usePageStore, type PageAsk } from "./pages/pageStore";
import { PREF_KEYS } from "./app/prefKeys";
import { isBooleanRecord, prefField } from "./app/prefs";

export const INSPECTOR_TABS = [
  "overview",
  "scripts",
  "contents",
  "lanes",
  "data",
  "source",
] as const;
export type InspectorTab = (typeof INSPECTOR_TABS)[number];

/** What the inspector is looking at. The first five come from the map, the rest from a drill-down. */
export type EntityRef =
  | { kind: "galaxy" }
  | { kind: "selection" }
  /** Two or more bodies selected in one system's view, above that system's page. */
  | { kind: "bodies"; system: number }
  | { kind: "lane"; a: number; b: number }
  | { kind: "nebula"; index: number }
  | { kind: "system"; id: number }
  | { kind: "colony"; id: number }
  | { kind: "fleet"; id: number }
  | { kind: "ship"; id: number }
  /** The station is keyed by its own id; the system it stands in is what the map focuses. */
  | { kind: "starbase"; system: number; id: number }
  | { kind: "megastructure"; id: number }
  | { kind: "country"; id: number }
  /** A part of a country's page, such as its leaders, opened from its card there. */
  | { kind: "country_part"; country: number; part: CountryPart }
  | { kind: "pop_group"; id: number }
  | { kind: "sector"; id: number }
  | { kind: "deposit"; id: number }
  /** A leader, read from the list of the country that owns them. */
  | { kind: "leader"; country: number; id: number }
  | { kind: "species"; id: number }
  /** A natural wormhole or shroud tunnel, keyed by its own id; the map focuses its system. */
  | { kind: "wormhole"; system: number; id: number }
  /**
   * A body, by the id its system's details give it: a save's planet id, or a scenario's own. Its
   * system is `NULL_ID` while nothing says which it is in.
   */
  | { kind: "body"; system: number; id: number }
  /** An ambient object a scenario system's own block places, by the id the ops address it by. */
  | { kind: "ambient_object"; system: number; id: number }
  /** A list or block inside an entity: a Data row drills into it rather than nesting. */
  | { kind: "nodelist"; parent: EntityAddr; path: string[]; of: EntityKind | null };

export interface Entry {
  ref: EntityRef;
  /** The breadcrumb text; the entity's name where it has one. */
  label: string;
  /** The message `label` words, where one did, to word again in another language. */
  message?: MessageRef;
  /** The dock tab the page was opened from, which Back returns to. */
  from?: DockTab;
  /** The ids of the list the page was opened from, in the order it had then, which its steps keep. */
  order?: readonly number[];
}

// The crumbs leave the galaxy out, so nothing shows this label.
// eslint-disable-next-line local/no-raw-words
export const GALAXY_ENTRY: Entry = { ref: { kind: "galaxy" }, label: "Galaxy" };

/** What a change took away, by the pages that showed it. */
export interface GonePages {
  /** Bodies the document rolls, by their systems. A document with planets of its own keeps them. */
  bodies?: readonly number[];
  /** Save planets and moons, by id. */
  planets?: readonly number[];
  megastructures?: readonly number[];
  colonies?: readonly number[];
  ambientObjects?: readonly number[];
  leaders?: readonly number[];
  fleets?: readonly number[];
  countries?: readonly number[];
}

/** The ref of kind `K`. */
type RefOf<K extends EntityRef["kind"]> = Extract<EntityRef, { kind: K }>;

/** Which tabs a kind's page offers; `tabsFor` turns it into the list. */
type TabPlan = "overview" | "data" | "system" | "leaf" | "entity" | "body";

/**
 * Where a ref's page lives, as an edit asks whether it touched it: in `systems`, in the cached
 * details of whichever system lists it under `listedIn`, or nowhere an edit reaches.
 */
export type RefHome =
  | { systems: readonly number[] }
  | { listedIn: "fleets_present" | "megastructures"; id: number }
  | null;

/** An entry's label, and the message it words where it is one. */
export function labelled(label: string | MessageRef): Pick<Entry, "label" | "message"> {
  return typeof label === "string" ? { label } : { label: messageText(label), message: label };
}

/** A read a page stands on: the page closes once it has landed and the document then holds no such thing. */
export interface PageRead {
  page: PageAsk;
  /** Read again once an edit makes it stale though another page is on top, and not only as it is shown. */
  covered: boolean;
}

/** What closes a page of one kind, besides the system its ref names going, which `renumber` says. */
interface Closing<R extends EntityRef> {
  /** Whether a deletion's `gone` names it. */
  gone(ref: R, gone: GonePages): boolean;
  /**
   * The read whose refusal closes it. Null for a page that goes only with its system or the
   * selection, and for one `bindStores` closes from another answer: an empire's leaders, the
   * galaxy's countries, or a system's details. A wormhole's Overview reads those details in place
   * of its view, so either closes it.
   */
  read(ref: R): PageRead | null;
}

/** What the inspector does with a ref of one kind. */
interface RefKind<R extends EntityRef> {
  key(ref: R): string;
  /** The entity it reads from, or null for what the map alone knows about. */
  addr(ref: R): EntityAddr | null;
  tabs: TabPlan;
  /** The ref with the system ids it names moved as `pairs` move them; null when its system is gone. */
  renumber(ref: R, pairs: Renumbering): R | null;
  home(ref: R): RefHome;
  closes: Closing<R>;
}

const unmoved = <R extends EntityRef>(ref: R) => ref;
const nothing = () => null;
const byId = (ref: { kind: string; id: number }) => `${ref.kind}:${ref.id}`;
const addrOf = (ref: { kind: EntityKind; id: number }): EntityAddr => ({
  kind: ref.kind,
  id: ref.id,
});

const unnamed = () => false;

/** Closes with the system its ref names, or with the selection where it names none. */
const WITH_ITS_PLACE = { gone: unnamed, read: nothing };

/** Whether a deletion names a page's id in its list `list`. */
function namedIn(list: Exclude<keyof GonePages, "bodies">) {
  return (ref: { id: number }, gone: GonePages) => gone[list]?.includes(ref.id) === true;
}

/** The view of `addr` at `path`, as the read a page stands on. */
function viewRead(addr: EntityAddr, path: readonly string[] = []): PageRead {
  return { page: { kind: "view", ask: { addr, path } }, covered: true };
}

/** A ref that only the map knows about, with no system to follow. */
function mapOnly<R extends EntityRef>(key: (ref: R) => string): RefKind<R> {
  return {
    key,
    addr: nothing,
    tabs: "overview",
    renumber: unmoved,
    home: nothing,
    closes: WITH_ITS_PLACE,
  };
}

/** A ref in a system it names, whose page goes when the system goes. */
function inSystem<R extends EntityRef & { system: number }>(
  key: (ref: R) => string,
  addr: (ref: R) => EntityAddr | null,
  tabs: TabPlan,
  closes: Closing<R>,
): RefKind<R> {
  return {
    key,
    addr,
    tabs,
    renumber(ref, pairs) {
      const system = renumberedId(pairs, ref.system);
      return system === null ? null : system === ref.system ? ref : { ...ref, system };
    },
    home: (ref) => ({ systems: [ref.system] }),
    closes,
  };
}

/** An entity read by its id, whose page no renumbering moves and its own view's refusal closes. */
function entity<R extends EntityRef & { kind: EntityKind; id: number }>(
  gone: (ref: { id: number }, gone: GonePages) => boolean,
  home: (ref: R) => RefHome = nothing,
): RefKind<R> {
  const closes = { gone, read: (ref: R) => viewRead(addrOf(ref)) };
  return { key: byId, addr: addrOf, tabs: "entity", renumber: unmoved, home, closes };
}

/** Every kind of ref, so a new kind fails to compile until its row is written. */
const REF_KINDS: { [K in EntityRef["kind"]]: RefKind<RefOf<K>> } = {
  galaxy: mapOnly(() => "galaxy"),
  selection: mapOnly(() => "selection"),
  bodies: inSystem((ref) => `bodies:${ref.system}`, nothing, "overview", WITH_ITS_PLACE),
  lane: {
    key: (ref) => `lane:${ref.a}-${ref.b}`,
    addr: nothing,
    tabs: "overview",
    renumber: (ref, pairs) => renumberedLane(pairs, ref),
    home: (ref) => ({ systems: [ref.a, ref.b] }),
    closes: WITH_ITS_PLACE,
  },
  nebula: mapOnly((ref) => `nebula:${ref.index}`),
  system: {
    key: byId,
    addr: addrOf,
    tabs: "system",
    renumber(ref, pairs) {
      const next = renumberedId(pairs, ref.id);
      return next === null ? null : next === ref.id ? ref : { ...ref, id: next };
    },
    home: (ref) => ({ systems: [ref.id] }),
    closes: WITH_ITS_PLACE,
  },
  colony: entity(namedIn("colonies")),
  fleet: entity(namedIn("fleets"), (ref) => ({ listedIn: "fleets_present", id: ref.id })),
  ship: entity(unnamed),
  starbase: inSystem<RefOf<"starbase">>(byId, addrOf, "entity", {
    gone: unnamed,
    read: (ref) => viewRead(addrOf(ref)),
  }),
  megastructure: entity(namedIn("megastructures"), (ref) => ({
    listedIn: "megastructures",
    id: ref.id,
  })),
  country: {
    ...entity<RefOf<"country">>(unnamed),
    closes: { gone: namedIn("countries"), read: nothing },
  },
  country_part: {
    ...mapOnly<RefOf<"country_part">>((ref) => `country_part:${ref.country}:${ref.part}`),
    closes: {
      gone: ({ country }, { countries }) => countries?.includes(country) === true,
      read: nothing,
    },
  },
  pop_group: entity(unnamed),
  sector: entity(unnamed),
  deposit: entity(unnamed),
  leader: {
    ...entity<RefOf<"leader">>(unnamed),
    tabs: "leaf",
    closes: { gone: namedIn("leaders"), read: nothing },
  },
  species: {
    ...entity<RefOf<"species">>(unnamed),
    closes: {
      gone: unnamed,
      read: ({ id }) => ({ page: { kind: "species", ask: id }, covered: false }),
    },
  },
  wormhole: inSystem<RefOf<"wormhole">>(byId, addrOf, "leaf", {
    gone: unnamed,
    read: (ref) => viewRead(addrOf(ref)),
  }),
  body: inSystem(
    (ref) => `body:${ref.system}:${ref.id}`,
    (ref) => (planetPages() ? { kind: "planet", id: ref.id } : null),
    "body",
    {
      gone(ref, gone) {
        const inSystem = gone.bodies?.includes(ref.system) === true;
        return (inSystem && !planetPages()) || gone.planets?.includes(ref.id) === true;
      },
      read: ({ id }) =>
        planetPages() ? { page: { kind: "planet", ask: id }, covered: true } : null,
    },
  ),
  ambient_object: inSystem<RefOf<"ambient_object">>(
    (ref) => `ambient_object:${ref.id}`,
    nothing,
    "overview",
    { gone: namedIn("ambientObjects"), read: nothing },
  ),
  nodelist: {
    key: (ref) => `nodelist:${ref.parent.kind}:${ref.parent.id}/${ref.path.join("/")}`,
    addr: (ref) => ref.parent,
    tabs: "data",
    renumber(ref, pairs) {
      if (ref.parent.kind !== "system") return ref;
      const parent = renumberedId(pairs, ref.parent.id);
      if (parent === null) return null;
      return parent === ref.parent.id ? ref : { ...ref, parent: { ...ref.parent, id: parent } };
    },
    home: nothing,
    closes: { gone: unnamed, read: (ref) => viewRead(ref.parent, ref.path) },
  },
};

/** The row for `ref`'s kind, typed for `ref`. */
function kindOf<R extends EntityRef>(ref: R): RefKind<R> {
  return REF_KINDS[ref.kind] as unknown as RefKind<R>;
}

/** The key of body `body`'s page, under which its picked class is kept. */
export function classPickKey(system: number, body: number): string {
  return refKey({ kind: "body", system, id: body });
}

export function refKey(ref: EntityRef): string {
  return kindOf(ref).key(ref);
}

/** The entity a ref reads from, or null for what the map alone knows about. */
export function entityAddr(ref: EntityRef): EntityAddr | null {
  return kindOf(ref).addr(ref);
}

/** Where `ref`'s page lives, as an edit asks whether it touched it. */
export function refHome(ref: EntityRef): RefHome {
  return kindOf(ref).home(ref);
}

/** The read whose refusal closes `ref`'s page, or null for a page no read closes. */
export function pageRead(ref: EntityRef): PageRead | null {
  return kindOf(ref).closes.read(ref);
}

/** Whether the open document has planets the entity reader reads, rather than bodies it rolls. */
function planetPages(): boolean {
  return !documentCapabilities(useFileSessionStore.getState()).rolled_layout;
}

/**
 * The system save planet `id` is in, as its page or the details say where neither is stale; null
 * while no fresh read places it.
 */
function planetSystem(id: number): number | null {
  const page = freshAnswer(usePageStore.getState().held, "planet", id);
  if (page?.system != null) return page.system;
  const { details, stale } = useDetailsStore.getState();
  for (const read of details.values()) {
    if (!stale.has(read.id) && read.planets.some((p) => p.id === id)) return read.id;
  }
  return null;
}

/**
 * What a drill onto `addr` opens. A station or a wormhole carries the system it stands in, so a
 * link with no system to give it stays where it is. A planet goes through `openPlanet`, and a
 * leader's page needs the country that owns them, which an address doesn't carry.
 */
export function refFor(addr: EntityAddr, system: number | null): EntityRef | null {
  if (addr.kind === "planet" || addr.kind === "leader") return null;
  if (addr.kind !== "starbase" && addr.kind !== "wormhole") return { kind: addr.kind, id: addr.id };
  return system === null ? null : { kind: addr.kind, system, id: addr.id };
}

/** Every `openPlanet`, and another document, starts a new one, so only the last click opens its page. */
const planetOpens = latest();

/** Forgets the planet pages `openPlanet` is waiting on. */
export function forgetPlanetOpens(): void {
  planetOpens.next();
}

/**
 * Drills onto save planet `id` from a link that knows only its id. A planet that no fresh read
 * places yet opens once its page is read, on the system the page names, or on `NULL_ID` where it
 * names none or couldn't be read, to say why. It doesn't open once another page or another such link
 * was opened meanwhile.
 */
export function openPlanet(id: number, label: string): void {
  const mine = planetOpens.next();
  const inspector = useInspectorStore.getState();
  const known = planetSystem(id);
  if (known !== null) {
    inspector.open(bodyEntry(known, id, label));
    return;
  }
  const top = inspector.stack[inspector.stack.length - 1];
  const land = () => {
    const { held, request } = usePageStore.getState();
    const page = heldPage(held, "planet", id);
    if (!planetOpens.is(mine)) return stop();
    if (page?.at.kind !== "fresh" && page?.at.kind !== "refused") return request("planet", id);
    stop();
    const system = page.answer?.value.system ?? NULL_ID;
    const { stack, open } = useInspectorStore.getState();
    if (stack[stack.length - 1] === top) open(bodyEntry(system, id, label));
  };
  const stop = usePageStore.subscribe(land);
  land();
}

/** The page body `id` of `system` opens. */
export function bodyEntry(system: number, id: number, label: string): Entry {
  return { ref: { kind: "body", system, id }, label };
}

/** What the open document lets a system's strip offer beyond the tabs every system has. */
export interface SystemTabs {
  /** The scripts that reach the system: a scenario with the game data loaded has them. */
  scripts: boolean;
  /**
   * The field table: a save's system is one, a scenario's is the handful of statements above. An
   * entity of a document without one, such as a scenario's ruin, shows its Overview alone.
   */
  data: boolean;
}

/**
 * The tabs an entity offers, in order; a kind whose entity lists nothing drops Contents, and
 * what a system offers beyond that is the open document's to say.
 */
export function tabsFor(
  ref: EntityRef,
  hasContents = true,
  system: SystemTabs = { scripts: true, data: true },
): InspectorTab[] {
  switch (kindOf(ref).tabs) {
    case "system": {
      const tabs: InspectorTab[] = ["overview"];
      if (system.scripts) tabs.push("scripts");
      tabs.push("contents", "lanes");
      if (system.data) tabs.push("data");
      tabs.push("source");
      return tabs;
    }
    case "overview":
      return ["overview"];
    case "data":
      return ["data"];
    case "leaf":
      return ["overview", "data", "source"];
    case "body":
      return entityAddr(ref) === null ? ["overview", "source"] : entityTabs(hasContents);
    case "entity":
      return system.data ? entityTabs(hasContents) : ["overview"];
  }
}

function entityTabs(hasContents: boolean): InspectorTab[] {
  return hasContents ? ["overview", "contents", "data", "source"] : ["overview", "data", "source"];
}

/** `ref` with the system ids it names moved as `pairs` move them; null when its system is gone. */
export function renumberedRef(ref: EntityRef, pairs: Renumbering): EntityRef | null {
  return kindOf(ref).renumber(ref, pairs);
}

export interface InspectorState {
  /** Never empty; `stack[0]` is what the map selection decided, the rest are drill-downs. */
  stack: Entry[];
  tab: InspectorTab;
  /** The tab each page was on as another was last opened over it, by page, which Back returns to. */
  leftOn: Readonly<Record<string, InspectorTab>>;
  /** Sections the user has opened or closed by hand, by key; the rest use their own default. */
  sections: Record<string, boolean>;
  /**
   * Groups the user has opened or closed by hand, by group and page, for this session; the rest
   * use their own default.
   */
  groups: Record<string, boolean>;
  /**
   * The section to scroll to, or the field to focus, once it is on the page; null when none is
   * asked for, or the reader has gone elsewhere since.
   */
  reveal: string | null;
  /**
   * The class picked in each body page's class list, by page, for this session; a page not here
   * shows Any.
   */
  classPicks: Record<string, string>;
  /** Follows the map selection: a different entity restarts the stack, the same one leaves it alone. */
  setRoot(entry: Entry): void;
  /** Puts `entry` under the pages over the root, for what they show has moved there. */
  moveRoot(entry: Entry): void;
  /**
   * Follows an edit that renumbered systems: every page on a moved system names its new id, and
   * a page on a removed one, or on a body it held, closes with everything opened from it.
   */
  renumber(pairs: Renumbering): void;
  /** Drills into a child of the entity on top of the stack. */
  open(entry: Entry): void;
  /** Shows `entry` in place of the page on top, whose list it steps through and Back still leads where it did. */
  step(entry: Entry): void;
  /**
   * Opens an entity's page from outside the inspector: on its Overview, straight above the map's
   * root, with the dock turned to the inspector.
   */
  openPage(entry: Entry): void;
  /**
   * Opens a page clicked in the system view: straight above the map's root, so clicks never pile
   * up crumbs, with the dock turned to the inspector as a selection turns it.
   */
  openFromMap(entry: Entry): void;
  /** Opens `entry` as `openFromMap` does, on its Overview, with the focus on the field `reveal` names. */
  openFieldFromMap(entry: Entry, field: string): void;
  /** Forgets the class picked on every body page in `systems`, or on every one without. */
  dropClassPicks(systems?: readonly number[]): void;
  /** Moves every page on one of `bodies` to `system`, where a move has taken them. */
  moveBodies(bodies: readonly number[], system: number): void;
  /** Moves every page on leader `id` to `country`, where a move has taken them. */
  moveLeader(id: number, country: number): void;
  /**
   * Closes every page on something `gone` names, with everything opened from it. A stack rooted
   * on one of them restarts on `root`.
   */
  dropPages(gone: GonePages, root?: Entry): void;
  /** Closes the page on each of `refs`, as `dropPages` does. */
  closePages(refs: readonly EntityRef[]): void;
  /**
   * The Galaxy crumb: pops a stack that stands on the galaxy back to it, and says so. A stack
   * rooted on a selection says false, and clearing the selection restarts it instead.
   */
  home(): boolean;
  /** Pops one crumb, turning the dock back to the tab the page came from, if another. */
  back(): void;
  /** The dock tab Back leaves the reader on. */
  backTo(): DockTab;
  /**
   * What Esc does first: pops one crumb, and says so. With nothing to pop, or with the dock
   * showing anything but the inspector, it says false and Esc clears the selection instead.
   */
  escape(): boolean;
  /** Goes back to the crumb at `depth`, dropping everything below it. */
  popTo(depth: number): void;
  setTab(tab: InspectorTab): void;
  /**
   * Shows the Galaxy page with section `open` opened, and turns the dock to the inspector, opening
   * it if collapsed. The map selection decides the root, so a caller with a selection clears it
   * first. The tab stays, for the next entity that offers it.
   */
  showGalaxy(open?: string): void;
  /**
   * Shows the page the stack is rooted on, the system's own in a system view, on its Overview with
   * `section` opened and scrolled to.
   */
  showSystemSection(section: string): void;
  /** What `reveal` names has been scrolled to or focused, or is no longer wanted. */
  revealed(): void;
  /** Closes section `key`, as a click on its header would. */
  closeSection(key: string): void;
  toggleSection(key: string, fallback: boolean): void;
  toggleGroup(key: string, fallback: boolean): void;
  /**
   * Picks `className` in the class list of body `body`'s page, and reads what the body rolls as
   * it. `null`, or the class already picked, goes back to Any.
   */
  pickClass(system: number, body: number, className: string | null): void;
  /** Drops the user's choice for each of `keys`, so those sections take their default again. */
  resetSections(keys: readonly string[]): void;
  collapsed(key: string, fallback: boolean): boolean;
}

const SECTIONS = prefField<Record<string, boolean>>(
  PREF_KEYS.inspectorSections,
  {},
  isBooleanRecord,
);

/** The page megastructure `id` opens. */
export function megastructureEntry(id: number, label: string): Entry {
  return { ref: { kind: "megastructure", id }, label };
}

/** The page fleet `id` opens. */
export function fleetEntry(id: number, label: string): Entry {
  return { ref: { kind: "fleet", id }, label };
}

/** The page ambient object `id` of `system` opens. */
export function ambientObjectEntry(system: number, id: number, label: string): Entry {
  return { ref: { kind: "ambient_object", system, id }, label };
}

/** The page starbase `id` of `system` opens. */
export function starbaseEntry(system: number, id: number, label: string): Entry {
  return { ref: { kind: "starbase", system, id }, label };
}

/** The page leader `id` of `country` opens. */
export function leaderEntry(country: number, id: number, label: string): Entry {
  return { ref: { kind: "leader", country, id }, label };
}

/** The page a wormhole in system `system` opens, named as its plate is. */
export function wormholeEntry(system: number, id: number, label: string): Entry {
  return { ref: { kind: "wormhole", system, id }, label };
}

/** What a system's strip offers on a document with `capabilities`: its scripts while game data is loaded, and its field table. */
export function systemTabsOf(capabilities: Capabilities, gameDataReady: boolean): SystemTabs {
  return { scripts: capabilities.scripts && gameDataReady, data: capabilities.details };
}

function systemTabsNow(): SystemTabs {
  return systemTabsOf(
    documentCapabilities(useFileSessionStore.getState()),
    hasGameData(useGameDataStore.getState()),
  );
}

/** The tab to show for `ref`: the current one when the entity offers it, else its first. */
function tabFor(ref: EntityRef, tab: InspectorTab): InspectorTab {
  const tabs = tabsFor(ref, true, systemTabsNow());
  return tabs.includes(tab) ? tab : tabs[0];
}

/**
 * `stack` up to its first page `closing` picks out, or `root` alone where that is the first of all;
 * the same stack where it picks none.
 */
function stackWithout(stack: Entry[], closing: (ref: EntityRef) => boolean, root: Entry): Entry[] {
  const at = stack.findIndex(({ ref }) => closing(ref));
  if (at < 0) return stack;
  return at === 0 ? [root] : stack.slice(0, at);
}

/** The inspector on `stack`, with the tab its top page offers and no section sought. */
function goTo(stack: Entry[], tab: InspectorTab): Pick<InspectorState, "stack" | "tab" | "reveal"> {
  return { stack, tab: tabFor(stack[stack.length - 1].ref, tab), reveal: null };
}

/** Keeps the tab of the page on top as another opens over it. */
function leaving({ stack, tab, leftOn }: InspectorState): Pick<InspectorState, "leftOn"> {
  return { leftOn: { ...leftOn, [refKey(stack[stack.length - 1].ref)]: tab } };
}

/** The inspector gone back to `stack`, on the tab its top page was left on. */
function backOn({ tab, leftOn }: InspectorState, stack: Entry[]): ReturnType<typeof goTo> {
  return goTo(stack, leftOn[refKey(stack[stack.length - 1].ref)] ?? tab);
}

/** `sections` with `key` open, saved where it was not. */
function opened(sections: Record<string, boolean>, key: string): Record<string, boolean> {
  if (sections[key] === false) return sections;
  const next = { ...sections, [key]: false };
  SECTIONS.save(next);
  return next;
}

export const useInspectorStore = create<InspectorState>((set, get) => ({
  stack: [GALAXY_ENTRY],
  tab: "overview",
  leftOn: {},
  sections: SECTIONS.read(),
  groups: {},
  reveal: null,
  classPicks: {},

  setRoot(entry) {
    const { stack, tab } = get();
    if (refKey(stack[0].ref) === refKey(entry.ref)) {
      if (stack[0].label !== entry.label) set({ stack: [entry, ...stack.slice(1)] });
      return;
    }
    set(goTo([entry], tab));
  },

  moveRoot(entry) {
    set({ stack: [entry, ...get().stack.slice(1)] });
  },

  renumber(pairs) {
    const { stack, tab } = get();
    const next: Entry[] = [];
    for (const entry of stack) {
      const ref = renumberedRef(entry.ref, pairs);
      if (ref === null) break;
      next.push(ref === entry.ref ? entry : { ...entry, ref });
    }
    if (next.length === 0) {
      set(goTo([GALAXY_ENTRY], tab));
      return;
    }
    if (next.length === stack.length && next.every((entry, i) => entry === stack[i])) return;
    set({ stack: next, tab: tabFor(next[next.length - 1].ref, tab) });
  },

  open(entry) {
    const { stack, tab } = get();
    const top = stack[stack.length - 1];
    if (refKey(top.ref) === refKey(entry.ref)) return;
    set({ ...goTo([...stack, entry], tab), ...leaving(get()) });
  },

  step(entry) {
    const { stack, tab } = get();
    const top = stack[stack.length - 1];
    set({ stack: [...stack.slice(0, -1), { ...top, ...entry }], tab: tabFor(entry.ref, tab) });
  },

  openPage(entry) {
    const root = get().stack[0];
    const from = useLayoutStore.getState().tab;
    const page = from === "inspector" ? entry : { ...entry, from };
    const stack = refKey(root.ref) === refKey(entry.ref) ? [root] : [root, page];
    set({ stack, tab: tabsFor(entry.ref)[0], reveal: null, ...leaving(get()) });
    useLayoutStore.getState().showInspector();
  },

  openFromMap(entry) {
    const { stack, tab } = get();
    const root = stack[0];
    const next = refKey(root.ref) === refKey(entry.ref) ? [root] : [root, entry];
    set({ ...goTo(next, tab), ...leaving(get()) });
    useLayoutStore.getState().revealInspector();
  },

  openFieldFromMap(entry, field) {
    get().openFromMap(entry);
    set({ tab: "overview", reveal: field });
  },

  dropClassPicks(systems) {
    const picks = get().classPicks;
    const kept = Object.entries(picks).filter(
      ([key]) =>
        systems !== undefined && !systems.some((system) => key.startsWith(`body:${system}:`)),
    );
    if (kept.length === Object.keys(picks).length) return;
    set({ classPicks: Object.fromEntries(kept) });
  },

  moveBodies(bodies, system) {
    const { stack } = get();
    const moved = (ref: EntityRef) =>
      ref.kind === "body" && ref.system !== system && bodies.includes(ref.id);
    if (!stack.some(({ ref }) => moved(ref))) return;
    set({
      stack: stack.map((entry) =>
        entry.ref.kind === "body" && moved(entry.ref)
          ? { ...entry, ref: { ...entry.ref, system } }
          : entry,
      ),
    });
  },

  moveLeader(id, country) {
    // The order the page was opened in is the empire's they left.
    set({
      stack: get().stack.map((entry) =>
        entry.ref.kind === "leader" && entry.ref.id === id
          ? { ...entry, ref: { ...entry.ref, country }, order: undefined }
          : entry,
      ),
    });
  },

  dropPages(gone, root = GALAXY_ENTRY) {
    const { stack } = get();
    const next = stackWithout(stack, (ref) => kindOf(ref).closes.gone(ref, gone), root);
    if (next !== stack) set(backOn(get(), next));
  },

  closePages(refs) {
    const { stack } = get();
    const keys = new Set(refs.map(refKey));
    const next = stackWithout(stack, (ref) => keys.has(refKey(ref)), GALAXY_ENTRY);
    if (next !== stack) set(backOn(get(), next));
  },

  home() {
    if (get().stack[0].ref.kind !== "galaxy") return false;
    get().popTo(0);
    return true;
  },

  back() {
    const to = get().backTo();
    get().popTo(get().stack.length - 2);
    if (to !== "inspector") useLayoutStore.getState().setTab(to);
  },

  backTo() {
    const { stack } = get();
    return stack[stack.length - 1].from ?? "inspector";
  },

  escape() {
    const layout = useLayoutStore.getState();
    if (layout.collapsed || layout.tab !== "inspector") return false;
    if (get().stack.length < 2) return false;
    get().back();
    return true;
  },

  popTo(depth) {
    const { stack } = get();
    if (depth < 0) return;
    if (depth >= stack.length - 1) {
      get().revealed();
      return;
    }
    set(backOn(get(), stack.slice(0, depth + 1)));
  },

  setTab(tab) {
    set({ tab, reveal: null });
  },

  showGalaxy(open) {
    const { stack, sections } = get();
    if (stack.length > 1 || stack[0].ref.kind !== "galaxy") {
      set({ stack: [stack[0].ref.kind === "galaxy" ? stack[0] : GALAXY_ENTRY] });
    }
    if (open !== undefined) set({ sections: opened(sections, open) });
    get().revealed();
    useLayoutStore.getState().expandDock();
    useLayoutStore.getState().showInspector();
  },

  showSystemSection(section) {
    const { stack, sections } = get();
    const page = { stack: [stack[0]], tab: "overview" as const };
    set({ ...page, sections: opened(sections, section), reveal: section });
    useLayoutStore.getState().revealInspector();
  },

  revealed() {
    set({ reveal: null });
  },

  closeSection(key) {
    const { sections } = get();
    if (sections[key] === true) return;
    const next = { ...sections, [key]: true };
    set({ sections: next });
    SECTIONS.save(next);
  },

  toggleSection(key, fallback) {
    const sections = { ...get().sections, [key]: !get().collapsed(key, fallback) };
    set({ sections });
    SECTIONS.save(sections);
  },

  toggleGroup(key, fallback) {
    const groups = get().groups;
    set({ groups: { ...groups, [key]: !(groups[key] ?? fallback) } });
  },

  pickClass(system, body, className) {
    const key = classPickKey(system, body);
    const { [key]: picked, ...rest } = get().classPicks;
    if (className === null || className === picked) {
      set({ classPicks: rest });
      return;
    }
    set({ classPicks: { ...rest, [key]: className } });
    usePageStore.getState().request("classRolls", { system, body, className });
  },

  resetSections(keys) {
    const sections = { ...get().sections };
    let dropped = false;
    for (const key of keys) {
      if (key in sections) {
        delete sections[key];
        dropped = true;
      }
    }
    if (!dropped) return;
    set({ sections });
    SECTIONS.save(sections);
  },

  collapsed(key, fallback) {
    return get().sections[key] ?? fallback;
  },
}));
