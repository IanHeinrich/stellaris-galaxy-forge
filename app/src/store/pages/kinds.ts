/**
 * Every kind of thing a page reads from the open document, one row each: how it is read, what tells
 * one from another, and what makes the answer stale. A new kind is a row in `PageKinds` and one in
 * `PAGE_KINDS`.
 */
import * as ipc from "../../api/ipc";
import type { ClassRolls } from "../../generated/ClassRolls";
import type { DiplomacyView } from "../../generated/DiplomacyView";
import type { EditResult } from "../../generated/EditResult";
import type { EmpireSpecies } from "../../generated/EmpireSpecies";
import type { EntityAddr } from "../../generated/EntityAddr";
import type { EntityKind } from "../../generated/EntityKind";
import type { EntitySchema } from "../../generated/EntitySchema";
import type { EntitySource } from "../../generated/EntitySource";
import type { EntityView } from "../../generated/EntityView";
import type { FederationView } from "../../generated/FederationView";
import type { GovernmentView } from "../../generated/GovernmentView";
import type { InitializerDefinition } from "../../generated/InitializerDefinition";
import type { LeaderFace } from "../../generated/LeaderFace";
import type { LeaderView } from "../../generated/LeaderView";
import type { MapKnowledge } from "../../generated/MapKnowledge";
import type { PlanetPage } from "../../generated/PlanetPage";
import type { Powers } from "../../generated/Powers";
import type { RelicsView } from "../../generated/RelicsView";
import type { ResourceAmount } from "../../generated/ResourceAmount";
import type { ResearchView } from "../../generated/ResearchView";
import type { SpeciesView } from "../../generated/SpeciesView";
import type { SystemDetails } from "../../generated/SystemDetails";
import type { SystemScripts } from "../../generated/SystemScripts";
import type { Standings } from "../../generated/Standings";
import type { WarInHeaven } from "../../generated/WarInHeaven";
import type { WarView } from "../../generated/WarView";
import { renumbering } from "../../lib/renumber";

/** One level of an entity: a drill into it reads a level of its own. */
export interface ViewAsk {
  addr: EntityAddr;
  path: readonly string[];
}

/** A save body read alone, in the system it names, else `system`. */
export interface UnlistedAsk {
  id: number;
  system: number;
}

/** What country `country` knows of the galaxy, or of `systems` alone. */
export interface KnowledgeAsk {
  country: number;
  systems: readonly number[] | null;
}

/** What a scenario body rolls as one class. */
export interface ClassRollsAsk {
  system: number;
  body: number;
  className: string;
}

/** A save species, with the portrait it is drawn with. */
export type SpeciesRead = SpeciesView & { face: LeaderFace | null };

/** What each kind is asked by, and what it answers. */
export interface PageKinds {
  view: { ask: ViewAsk; value: EntityView };
  /** An entity's whole text, not one per level. */
  source: { ask: EntityAddr; value: EntitySource };
  schema: { ask: EntityKind; value: EntitySchema };
  /** A save body's page, by its planet id. */
  planet: { ask: number; value: PlanetPage };
  /** A save body and its moons where its system's details don't list it; `null` where the save holds none. */
  unlisted: { ask: UnlistedAsk; value: SystemDetails | null };
  /** What a save country has of each resource; `null` for one that keeps none. */
  stored: { ask: number; value: ResourceAmount[] | null };
  /** The leaders a save country owns, in the order its page lists them. */
  leaders: { ask: number; value: LeaderView[] };
  /** A save country's government; `null` for one without any. */
  government: { ask: number; value: GovernmentView | null };
  /** What a save country has researched; `null` for one that researches nothing. */
  research: { ask: number; value: ResearchView | null };
  /** The relics of a save country and of the others; `null` for one that can have none. */
  relics: { ask: number; value: RelicsView | null };
  /** How a save country stands with the others; `null` for one that is no empire. */
  diplomacy: { ask: number; value: DiplomacyView | null };
  /** The wars, federations and fallen empires of a save. */
  powers: { ask: null; value: Powers };
  /** Every empire of a save, in blocs and two by two. */
  standings: { ask: null; value: Standings };
  /** The fallen empires of a save and how far its War in Heaven is. */
  warInHeaven: { ask: null; value: WarInHeaven };
  war: { ask: number; value: WarView };
  federation: { ask: number; value: FederationView };
  species: { ask: number; value: SpeciesRead };
  /** The species of a save country's pops, its founder species first. */
  empireSpecies: { ask: number; value: EmpireSpecies[] };
  knowledge: { ask: KnowledgeAsk; value: MapKnowledge };
  /** What the loaded scripts say about a scenario system; `null` where none reach it. */
  scripts: { ask: number; value: SystemScripts | null };
  /** An initializer as the game data defines it, by name. */
  definition: { ask: string; value: InitializerDefinition };
  classRolls: { ask: ClassRollsAsk; value: ClassRolls };
}

export type PageKind = keyof PageKinds;
export type AskOf<K extends PageKind> = PageKinds[K]["ask"];
export type ValueOf<K extends PageKind> = PageKinds[K]["value"];

/** What an applied edit, undo or redo changed, as the rows ask of it. */
export interface PageEdit {
  /** Whether it rewrote entity `id` of `kind`. */
  wrote(kind: EntityKind, id: number): boolean;
  /** The ids of the entities of `kind` it rewrote. */
  written(kind: EntityKind): readonly number[];
  /** Every system it edited or took away. */
  systems: ReadonlySet<number>;
  /** The systems whose rolled bodies it changed. */
  rolled: ReadonlySet<number>;
  /** The system ids it took away or gave to another system. */
  moved: ReadonlySet<number>;
  /** It moved the save's date, which changes the dates of more than it names. */
  redated: boolean;
}

export function pageEdit(result: EditResult, redated: boolean): PageEdit {
  const { touched_entities, details_stale, delta } = result;
  const written = (kind: EntityKind) =>
    touched_entities.filter((addr) => addr.kind === kind).map((addr) => addr.id);
  const moved = new Set(
    renumbering(delta).flatMap(([before, after]) => (after === null ? [before] : [before, after])),
  );
  return {
    wrote: (kind, id) => touched_entities.some((addr) => addr.kind === kind && addr.id === id),
    written,
    systems: new Set([
      ...written("system"),
      ...details_stale,
      ...delta.systems.map((node) => node.id),
      ...moved,
    ]),
    rolled: new Set(result.keeps_bodies === true ? [] : details_stale),
    moved,
    redated,
  };
}

export interface PageRow<A, T> {
  read(ask: A): Promise<T>;
  /** What tells one ask of the kind from another. */
  key(ask: A): string;
  /**
   * Whether `edit` may have changed the answer to `ask`, last read as `value`: undefined while no
   * fresh answer is here to say what it lists. Null for what no edit changes.
   */
  edited: ((edit: PageEdit, ask: A, value: T | undefined) => boolean) | null;
  /** The answer comes from the loaded game data too: other game data, or its language, stales it. */
  gameData: boolean;
  /** The systems `ask` names, whose ids an edit can give to others: the answer then goes at once. */
  systems?(ask: A): readonly number[];
  /** What `edit` makes worth reading though it may never have been. */
  finds?(edit: PageEdit): readonly A[];
  /** Whether `ask` takes the place of `other`, whose answer nothing shows any more. */
  replaces?(ask: A, other: A): boolean;
}

/** What an edit to can move pops, or change whose they are. */
const HOLDS_POPS = ["species", "pop_group", "colony", "planet", "country"] as const;

const movesPops = (edit: PageEdit) =>
  edit.moved.size > 0 || HOLDS_POPS.some((kind) => edit.written(kind).length > 0);

/** Whether `edit` rewrote one of `bodies`. */
const wroteOneOf = (edit: PageEdit, bodies: readonly { id: number }[]) =>
  bodies.some(({ id }) => edit.wrote("planet", id));

/** A wormhole's text names no system, nor a colony's its planet, so an edit to any stales it. */
function entityEdited(edit: PageEdit, { kind, id }: EntityAddr): boolean {
  if (edit.wrote(kind, id)) return true;
  if (kind === "wormhole") return edit.systems.size > 0;
  return kind === "colony" && edit.written("planet").length > 0;
}

const systemOf = ({ kind, id }: EntityAddr) => (kind === "system" ? [id] : []);

/** Whether `edit` rewrote the planet or empire `leader` is posted to, whose name their row shows. */
function postingEdited(edit: PageEdit, { posting }: LeaderView): boolean {
  if (posting === null || posting.id === null) return false;
  if (posting.kind === "planet") return edit.wrote("planet", posting.id);
  return posting.kind === "empire" && edit.wrote("country", posting.id);
}

const addrKey = ({ kind, id }: EntityAddr) => `${kind}:${id}`;

export const PAGE_KINDS: { [K in PageKind]: PageRow<AskOf<K>, ValueOf<K>> } = {
  view: {
    read: ({ addr, path }) => ipc.getEntity(addr, [...path]),
    key: ({ addr, path }) => [addrKey(addr), ...path].join("/"),
    edited: (edit, { addr }) => entityEdited(edit, addr),
    gameData: false,
    systems: ({ addr }) => systemOf(addr),
  },
  source: {
    read: (addr) => ipc.getEntitySource(addr),
    key: addrKey,
    edited: entityEdited,
    gameData: false,
    systems: systemOf,
  },
  schema: {
    read: (kind) => ipc.getEntitySchema(kind),
    key: (kind) => kind,
    edited: null,
    gameData: false,
  },
  planet: {
    read: (id) => ipc.getPlanetPage(id),
    key: String,
    // The page lists who surveyed the body and whose anomalies it holds, which an edit reports as
    // the country's alone.
    edited(edit, id, page) {
      if (edit.wrote("planet", id) || edit.written("country").length > 0) return true;
      if (page === undefined) return edit.systems.size > 0 || edit.written("planet").length > 0;
      const moved = page.system !== null && edit.moved.has(page.system);
      return moved || wroteOneOf(edit, page.moons);
    },
    gameData: true,
  },
  unlisted: {
    read: ({ id, system }) => ipc.getUnlistedBody(id, system),
    key: ({ id }) => String(id),
    // Its star's class comes from its system.
    edited(edit, { id, system }, alone) {
      if (edit.wrote("planet", id) || edit.systems.has(system)) return true;
      if (alone === undefined) return edit.systems.size > 0 || edit.written("planet").length > 0;
      return alone !== null && (edit.systems.has(alone.id) || wroteOneOf(edit, alone.planets));
    },
    gameData: true,
  },
  stored: {
    read: (country) => ipc.getStoredResources(country),
    key: String,
    edited: (edit, country) => edit.wrote("country", country),
    gameData: false,
  },
  leaders: {
    read: (country) => ipc.getLeaders(country),
    key: String,
    edited(edit, country, leaders) {
      if (edit.wrote("country", country)) return true;
      if (leaders === undefined) {
        return edit.written("planet").length > 0 || edit.written("country").length > 0;
      }
      return leaders.some((leader) => postingEdited(edit, leader));
    },
    gameData: true,
    // The leader it rewrote may belong to any country it rewrote with them.
    finds: (edit) => (edit.written("leader").length > 0 ? edit.written("country") : []),
  },
  government: {
    read: (country) => ipc.getGovernment(country),
    key: String,
    // Its founder species' traits say which civics an empire can use.
    edited: (edit, country) => edit.wrote("country", country) || edit.written("species").length > 0,
    gameData: true,
  },
  research: {
    read: (country) => ipc.getResearch(country),
    key: String,
    // Its founder species' traits decide some of what it can be offered.
    edited: (edit, country) => edit.wrote("country", country) || edit.written("species").length > 0,
    gameData: true,
  },
  relics: {
    read: (country) => ipc.getRelics(country),
    key: String,
    // It lists what the other empires have, and some bonuses ask what its founder species is.
    edited: (edit) => edit.written("country").length > 0 || edit.written("species").length > 0,
    gameData: true,
  },
  diplomacy: {
    read: (country) => ipc.getDiplomacy(country),
    key: String,
    // It says what every other empire thinks of it, and who is whose subject.
    edited: (edit) => edit.written("country").length > 0,
    gameData: true,
  },
  powers: {
    read: () => ipc.getPowers(),
    key: () => "",
    edited: (edit) => edit.written("country").length > 0,
    gameData: true,
  },
  standings: {
    read: () => ipc.getStandings(),
    key: () => "",
    edited: (edit) => edit.written("country").length > 0,
    gameData: true,
  },
  warInHeaven: {
    read: () => ipc.getWarInHeaven(),
    key: () => "",
    edited: (edit) => edit.written("country").length > 0,
    gameData: false,
  },
  war: {
    read: (id) => ipc.getWar(id),
    key: String,
    // It counts the colonies of both sides, and who holds each.
    edited: (edit) => edit.written("country").length > 0 || edit.written("planet").length > 0,
    gameData: true,
  },
  federation: {
    read: (id) => ipc.getFederation(id),
    key: String,
    edited: (edit) => edit.written("country").length > 0,
    gameData: true,
  },
  species: {
    async read(id) {
      const species = await ipc.getSpecies(id);
      return { ...species, face: await ipc.getSpeciesFace(species).catch(() => null) };
    },
    key: String,
    edited: movesPops,
    gameData: true,
  },
  empireSpecies: {
    read: (country) => ipc.getEmpireSpecies(country),
    key: String,
    edited: movesPops,
    gameData: true,
  },
  knowledge: {
    read: ({ country, systems }) => ipc.getMapKnowledge(country, systems),
    key: ({ country, systems }) =>
      systems === null ? String(country) : `${country}/${systems.join(",")}`,
    // It counts every system and body.
    edited: (edit, { country }) => edit.wrote("country", country) || edit.systems.size > 0,
    gameData: false,
    systems: ({ systems }) => systems ?? [],
    replaces: (ask, other) => ask.systems !== null && other.systems !== null,
  },
  scripts: {
    read: (system) => ipc.getSystemScripts(system),
    key: String,
    edited: (edit, system) => edit.systems.has(system),
    gameData: true,
    systems: (system) => [system],
  },
  definition: {
    read: (name) => ipc.getInitializerDefinition(name),
    key: (name) => name,
    edited: null,
    gameData: true,
  },
  classRolls: {
    read: ({ system, body, className }) => ipc.getClassRolls(system, body, className),
    key: ({ system, body, className }) => `${system}:${body}:${className}`,
    edited: (edit, { system }) => edit.rolled.has(system),
    gameData: true,
    systems: ({ system }) => [system],
  },
};
