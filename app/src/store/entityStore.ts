import { create } from "zustand";
import * as ipc from "../api/ipc";
import type { EditResult } from "../generated/EditResult";
import type { EmpireSpecies } from "../generated/EmpireSpecies";
import type { EntityAddr } from "../generated/EntityAddr";
import type { EntityKind } from "../generated/EntityKind";
import type { EntitySchema } from "../generated/EntitySchema";
import type { EntitySource } from "../generated/EntitySource";
import type { EntityView } from "../generated/EntityView";
import type { GovernmentView } from "../generated/GovernmentView";
import type { LeaderFace } from "../generated/LeaderFace";
import type { LeaderView } from "../generated/LeaderView";
import type { MapKnowledge } from "../generated/MapKnowledge";
import type { PlanetPage } from "../generated/PlanetPage";
import type { ResourceAmount } from "../generated/ResourceAmount";
import type { SpeciesView } from "../generated/SpeciesView";
import type { SystemDetails } from "../generated/SystemDetails";
import { keyedReads, type KeyedReads } from "./reads";

/** One entity, whichever level of it is being read. */
export function addrKey(addr: EntityAddr): string {
  return `${addr.kind}:${addr.id}`;
}

/** One level of one entity: what the view cache is keyed by. */
export function viewKey(addr: EntityAddr, path: readonly string[] = []): string {
  return path.length === 0 ? addrKey(addr) : `${addrKey(addr)}/${path.join("/")}`;
}

/** An entity's whole text, which is one read of its own. */
function sourceKey(addr: EntityAddr): string {
  return `source/${addrKey(addr)}`;
}

/** A save body's page, which is one read of its own. */
export function planetPageKey(id: number): string {
  return `page/${addrKey({ kind: "planet", id })}`;
}

/** A save body read alone, where its system's details don't list it. */
export function unlistedKey(id: number): string {
  return `unlisted/${addrKey({ kind: "planet", id })}`;
}

/** A save country's stored resources, which are one read of their own. */
function storedKey(id: number): string {
  return `stored/${addrKey({ kind: "country", id })}`;
}

/** A save country's leaders, which are one read of their own. */
export function leadersKey(id: number): string {
  return `leaders/${addrKey({ kind: "country", id })}`;
}

/** A save country's government, which is one read of its own. */
export function governmentKey(id: number): string {
  return `government/${addrKey({ kind: "country", id })}`;
}

/** A save species' page, which is one read of its own. */
export function speciesKey(id: number): string {
  return `species/${addrKey({ kind: "species", id })}`;
}

/** The species of a save country's pops, which are one read of their own. */
function empireSpeciesKey(id: number): string {
  return `peoples/${addrKey({ kind: "country", id })}`;
}

const KNOWLEDGE_PREFIX = "knowledge/";

/** What a save country knows of the galaxy, or of `systems` alone, each one read of its own. */
export function knowledgeKey(id: number, systems: readonly number[] | null): string {
  const galaxy = `${KNOWLEDGE_PREFIX}${addrKey({ kind: "country", id })}`;
  return systems === null ? galaxy : `${galaxy}/${systems.join(",")}`;
}

const SCHEMA_PREFIX = "schema/";

/** A kind's schema, which no edit changes. */
function schemaKey(kind: EntityKind): string {
  return `${SCHEMA_PREFIX}${kind}`;
}

const READ_PREFIX = /^(source|page|unlisted|stored|leaders|government|species|peoples|knowledge)\//;

/** The entity a key belongs to: the read it names, without its kind of read or its path. */
function ownerOf(key: string): string {
  const body = key.replace(READ_PREFIX, "");
  const cut = body.indexOf("/");
  return cut === -1 ? body : body.slice(0, cut);
}

/** A save species, with the portrait it is drawn with. */
export type SpeciesRead = SpeciesView & { face: LeaderFace | null };

/** What an edit to can move pops, or change whose they are. */
const HOLDS_POPS: ReadonlySet<EntityKind> = new Set([
  "species",
  "pop_group",
  "colony",
  "planet",
  "country",
]);

export interface EntityState {
  /** Views by `viewKey`: one entry per level, so a drill keeps the level above it. */
  views: Map<string, EntityView>;
  /** Sources by `addrKey`; an entity has one whole text, not one per level. */
  sources: Map<string, EntitySource>;
  schemas: Map<EntityKind, EntitySchema>;
  /**
   * Save bodies' pages by planet id. A page an edit made stale stays until its fresh read lands,
   * so the inspector keeps showing it rather than a loading line.
   */
  pages: Map<number, PlanetPage>;
  /** The pages an edit made stale, read again on their next request. */
  stalePages: Set<number>;
  /** Save bodies and their moons read alone by planet id, `null` where the save holds none. */
  unlisted: Map<number, SystemDetails | null>;
  /** The bodies read alone that an edit made stale, kept until their fresh read lands, as pages are. */
  staleUnlisted: Set<number>;
  /** What each save country has of each resource, by country id; `null` for one that keeps none. */
  stored: Map<number, ResourceAmount[] | null>;
  /** The countries' resources that an edit made stale, kept until their fresh read lands, as pages are. */
  staleStored: Set<number>;
  /** The leaders each save country owns, by country id, in the order its page lists them. */
  leaders: Map<number, LeaderView[]>;
  /** The countries' leaders that an edit made stale, kept until their fresh read lands, as pages are. */
  staleLeaders: Set<number>;
  /** Each save country's government, by country id; `null` for one without any. */
  governments: Map<number, GovernmentView | null>;
  /** The governments that an edit made stale, kept until their fresh read lands, as pages are. */
  staleGovernments: Set<number>;
  /** The save species read, by id. */
  species: Map<number, SpeciesRead>;
  /** The species that an edit made stale, kept until their fresh read lands, as pages are. */
  staleSpecies: Set<number>;
  /** The species of each save country's pops, by country id, its founder species first. */
  empireSpecies: Map<number, EmpireSpecies[]>;
  /** The countries' species that an edit made stale, kept until their fresh read lands, as pages are. */
  staleEmpireSpecies: Set<number>;
  /**
   * What each save country knows of the galaxy, and what one knows of the systems last asked for,
   * by `knowledgeKey`.
   */
  knowledge: Map<string, MapKnowledge>;
  /** The knowledge that an edit made stale, kept until its fresh read lands, as pages are. */
  staleKnowledge: Set<string>;
  /** Reads asked for and not yet answered, by the key of what was asked for. */
  pending: Set<string>;
  /** What a refused read said, by the same key; a refused read is not asked for again. */
  errors: Map<string, string>;
  /** Bumped whenever anything lands, is dropped or is cleared. */
  version: number;
  /** Reads one level of an entity, unless the cache or a read in flight already answers for it. */
  request(addr: EntityAddr, path?: readonly string[]): void;
  requestSource(addr: EntityAddr): void;
  requestSchema(kind: EntityKind): void;
  requestPlanetPage(id: number): void;
  /** Reads save body `id` alone, in the system it names, else `system`. */
  requestUnlisted(id: number, system: number): void;
  requestStored(id: number): void;
  /** Reads the leaders country `country` owns. */
  requestLeaders(country: number): void;
  requestGovernment(country: number): void;
  requestSpecies(id: number): void;
  /** Reads the species of country `country`'s pops. */
  requestEmpireSpecies(country: number): void;
  /** Reads what `country` knows of the galaxy, or of `systems` alone. */
  requestKnowledge(country: number, systems: readonly number[] | null): void;
  /**
   * What an applied edit, undo or redo leaves behind: every entity it rewrote is stale, and so
   * is the page of every planet listing a rewritten moon, and the leaders of every country with
   * one posted to a rewritten planet or empire. A rewritten leader also stales the leaders of each
   * rewritten country not read yet, since they may be there now. A touched or removed system also
   * stales the wormhole reads and every country's knowledge of the map, and drops the page reads
   * in flight. A rewritten country stales every planet's page, since its lists say which bodies
   * it surveyed and whose anomalies it found, and the edit names no planet for them.
   * An edit that can move pops stales every species read, and one to a species every government,
   * since its founder species' traits say which civics an empire can use.
   */
  noteEdit(result: EditResult): void;
  /**
   * Game data loaded, reloaded or went away: faces, the leaders' order, the bodies read alone and
   * what a planet's page says a class change takes were read with the old.
   */
  noteGameData(): void;
  /** Drops every level and the source of each entity, so the next request reads it again. */
  invalidate(addrs: readonly EntityAddr[]): void;
  /** Invalidates every entity, as a new date does: it moves the dates of more than an edit names. */
  invalidateAll(): void;
  /** Marks every government stale, since the game data says which civics each empire can use. */
  staleAllGovernments(): void;
  clear(): void;
}

/** One kind of read, held in `pending` and `errors` under `key`. */
function entityReads<A, T>(
  fetch: (ask: A) => Promise<T>,
  key: (ask: A) => string,
  apply: (ask: A, value: T) => Partial<EntityState>,
): KeyedReads<A, string> {
  return keyedReads(([ask]: A[]) => fetch(ask), {
    key,
    batch: 1,
    answered: ([ask], value) => land(apply(ask, value)),
    failed: ([ask], message) =>
      land({ errors: new Map(useEntityStore.getState().errors).set(key(ask), message) }),
  });
}

/** `values` with the fresh `value` of `id`, and `stale` without it. */
function fresh<K, T>(
  values: ReadonlyMap<K, T>,
  stale: ReadonlySet<K>,
  id: K,
  value: T,
): [Map<K, T>, Set<K>] {
  const left = new Set(stale);
  left.delete(id);
  return [new Map(values).set(id, value), left];
}

/** `stale` with every id of `values` that `test` says an edit rewrote. */
function staled<K>(
  values: ReadonlyMap<K, unknown>,
  stale: ReadonlySet<K>,
  test: (id: K) => boolean,
): Set<K> {
  return new Set([...stale, ...[...values.keys()].filter(test)]);
}

interface ViewAsk {
  addr: EntityAddr;
  path: readonly string[];
}

const viewReads = entityReads(
  ({ addr, path }: ViewAsk) => ipc.getEntity(addr, [...path]),
  ({ addr, path }) => viewKey(addr, path),
  ({ addr, path }, view) => ({
    views: new Map(useEntityStore.getState().views).set(viewKey(addr, path), view),
  }),
);

const sourceReads = entityReads(
  (addr: EntityAddr) => ipc.getEntitySource(addr),
  sourceKey,
  (addr, source) => ({
    sources: new Map(useEntityStore.getState().sources).set(addrKey(addr), source),
  }),
);

const schemaReads = entityReads(
  (kind: EntityKind) => ipc.getEntitySchema(kind),
  schemaKey,
  (kind, schema) => ({ schemas: new Map(useEntityStore.getState().schemas).set(kind, schema) }),
);

const pageReads = entityReads(
  (id: number) => ipc.getPlanetPage(id),
  planetPageKey,
  (id, page) => {
    const state = useEntityStore.getState();
    const [pages, stalePages] = fresh(state.pages, state.stalePages, id, page);
    return { pages, stalePages };
  },
);

const unlistedReads = entityReads(
  ({ id, system }: { id: number; system: number }) => ipc.getUnlistedBody(id, system),
  ({ id }) => unlistedKey(id),
  ({ id }, alone) => {
    const state = useEntityStore.getState();
    const [unlisted, staleUnlisted] = fresh(state.unlisted, state.staleUnlisted, id, alone);
    return { unlisted, staleUnlisted };
  },
);

const storedReads = entityReads(
  (id: number) => ipc.getStoredResources(id),
  storedKey,
  (id, held) => {
    const state = useEntityStore.getState();
    const [stored, staleStored] = fresh(state.stored, state.staleStored, id, held);
    return { stored, staleStored };
  },
);

const leaderReads = entityReads(
  (country: number) => ipc.getLeaders(country),
  leadersKey,
  (country, list) => {
    const state = useEntityStore.getState();
    const [leaders, staleLeaders] = fresh(state.leaders, state.staleLeaders, country, list);
    return { leaders, staleLeaders };
  },
);

const governmentReads = entityReads(
  (country: number) => ipc.getGovernment(country),
  governmentKey,
  (country, read) => {
    const state = useEntityStore.getState();
    const [governments, staleGovernments] = fresh(
      state.governments,
      state.staleGovernments,
      country,
      read,
    );
    return { governments, staleGovernments };
  },
);

const speciesReads = entityReads(
  async (id: number): Promise<SpeciesRead> => {
    const species = await ipc.getSpecies(id);
    return { ...species, face: await ipc.getSpeciesFace(species).catch(() => null) };
  },
  speciesKey,
  (id, read) => {
    const state = useEntityStore.getState();
    const [species, staleSpecies] = fresh(state.species, state.staleSpecies, id, read);
    return { species, staleSpecies };
  },
);

const empireSpeciesReads = entityReads(
  (country: number) => ipc.getEmpireSpecies(country),
  empireSpeciesKey,
  (country, list) => {
    const state = useEntityStore.getState();
    const [empireSpecies, staleEmpireSpecies] = fresh(
      state.empireSpecies,
      state.staleEmpireSpecies,
      country,
      list,
    );
    return { empireSpecies, staleEmpireSpecies };
  },
);

interface KnowledgeAsk {
  country: number;
  systems: readonly number[] | null;
}

const knowledgeReads = entityReads(
  ({ country, systems }: KnowledgeAsk) => ipc.getMapKnowledge(country, systems),
  ({ country, systems }) => knowledgeKey(country, systems),
  ({ country, systems }, read) => {
    const state = useEntityStore.getState();
    const key = knowledgeKey(country, systems);
    // Every selection has a key of its own, so only the last one's counts are kept.
    const kept = [...state.knowledge].filter(([held]) => systems === null || ofGalaxy(held));
    const [knowledge, staleKnowledge] = fresh(new Map(kept), state.staleKnowledge, key, read);
    return { knowledge, staleKnowledge };
  },
);

/** Whether the knowledge under `key` is of the whole galaxy. */
function ofGalaxy(key: string): boolean {
  return key.replace(READ_PREFIX, "") === ownerOf(key);
}

const ALL_READS: Omit<KeyedReads<never, string>, "read">[] = [
  viewReads,
  sourceReads,
  schemaReads,
  pageReads,
  unlistedReads,
  storedReads,
  leaderReads,
  governmentReads,
  speciesReads,
  empireSpeciesReads,
  knowledgeReads,
];

function pendingNow(): Set<string> {
  return new Set(ALL_READS.flatMap((reads) => [...reads.pending()]));
}

export const useEntityStore = create<EntityState>((set, get) => ({
  views: new Map(),
  sources: new Map(),
  schemas: new Map(),
  pages: new Map(),
  stalePages: new Set(),
  unlisted: new Map(),
  staleUnlisted: new Set(),
  stored: new Map(),
  staleStored: new Set(),
  leaders: new Map(),
  staleLeaders: new Set(),
  governments: new Map(),
  staleGovernments: new Set(),
  species: new Map(),
  staleSpecies: new Set(),
  empireSpecies: new Map(),
  staleEmpireSpecies: new Set(),
  knowledge: new Map(),
  staleKnowledge: new Set(),
  pending: new Set(),
  errors: new Map(),
  version: 0,

  request(addr, path = []) {
    const key = viewKey(addr, path);
    begin(viewReads, { addr, path }, key, get().views.has(key));
  },

  requestSource(addr) {
    begin(sourceReads, addr, sourceKey(addr), get().sources.has(addrKey(addr)));
  },

  requestSchema(kind) {
    begin(schemaReads, kind, schemaKey(kind), get().schemas.has(kind));
  },

  requestPlanetPage(id) {
    const cached = get().pages.has(id) && !get().stalePages.has(id);
    begin(pageReads, id, planetPageKey(id), cached);
  },

  requestUnlisted(id, system) {
    const cached = get().unlisted.has(id) && !get().staleUnlisted.has(id);
    begin(unlistedReads, { id, system }, unlistedKey(id), cached);
  },

  requestStored(id) {
    const cached = get().stored.has(id) && !get().staleStored.has(id);
    begin(storedReads, id, storedKey(id), cached);
  },

  requestLeaders(country) {
    const cached = get().leaders.has(country) && !get().staleLeaders.has(country);
    begin(leaderReads, country, leadersKey(country), cached);
  },

  requestGovernment(country) {
    const cached = get().governments.has(country) && !get().staleGovernments.has(country);
    begin(governmentReads, country, governmentKey(country), cached);
  },

  requestSpecies(id) {
    const cached = get().species.has(id) && !get().staleSpecies.has(id);
    begin(speciesReads, id, speciesKey(id), cached);
  },

  requestEmpireSpecies(country) {
    const cached = get().empireSpecies.has(country) && !get().staleEmpireSpecies.has(country);
    begin(empireSpeciesReads, country, empireSpeciesKey(country), cached);
  },

  requestKnowledge(country, systems) {
    const key = knowledgeKey(country, systems);
    const cached = get().knowledge.has(key) && !get().staleKnowledge.has(key);
    if (systems !== null) {
      const others = [...knowledgeReads.pending()].filter((k) => k !== key && !ofGalaxy(k));
      knowledgeReads.drop(others);
      if (others.length > 0) set({ pending: pendingNow() });
    }
    begin(knowledgeReads, { country, systems }, key, cached);
  },

  noteEdit(result) {
    const systems = new Set([
      ...result.touched_entities.filter((addr) => addr.kind === "system").map((addr) => addr.id),
      ...result.details_stale,
      ...(result.delta.removed ?? []),
    ]);
    const wormholes = systems.size > 0 ? readsOf("wormhole", get()) : [];
    const planets = new Set(
      result.touched_entities.filter((addr) => addr.kind === "planet").map((addr) => addr.id),
    );
    const colonies = planets.size > 0 ? readsOf("colony", get()) : [];
    const hosts = [...get().pages.values()]
      .filter((page) => page.moons.some((moon) => planets.has(moon.id)))
      .map((page): EntityAddr => ({ kind: "planet", id: page.id }));
    const aloneHosts = [...get().unlisted]
      .filter(([, read]) => read?.planets.some((p) => planets.has(p.id)) === true)
      .map(([id]): EntityAddr => ({ kind: "planet", id }));
    const touched = new Set(result.touched_entities.map(addrKey));
    const employers = [...get().leaders]
      .filter(([, list]) => list.some((leader) => touched.has(postingKey(leader))))
      .map(([id]): EntityAddr => ({ kind: "country", id }));
    get().invalidate([
      ...result.touched_entities,
      ...hosts,
      ...aloneHosts,
      ...employers,
      ...wormholes,
      ...colonies,
    ]);
    if (systems.size > 0) {
      staleAloneIn(systems);
      dropPendingPages();
      const { removed = [], renumbered = [] } = result.delta;
      staleEveryKnowledge(removed.length > 0 || renumbered.length > 0);
    }
    if (result.touched_entities.some((addr) => addr.kind === "country")) staleEveryPage();
    if (result.touched_entities.some((addr) => addr.kind === "leader")) {
      const countries = result.touched_entities.filter((addr) => addr.kind === "country");
      set({ staleLeaders: new Set([...get().staleLeaders, ...countries.map((addr) => addr.id)]) });
    }
    const removed = (result.delta.removed ?? []).length > 0;
    if (removed || result.touched_entities.some((addr) => HOLDS_POPS.has(addr.kind))) {
      staleEverySpecies();
    }
    if (result.touched_entities.some((addr) => addr.kind === "species")) {
      get().staleAllGovernments();
    }
  },

  noteGameData() {
    const { leaders, staleLeaders, unlisted, version } = get();
    leaderReads.drop(leaderReads.pending());
    unlistedReads.drop(unlistedReads.pending());
    set({
      staleLeaders: new Set([...staleLeaders, ...leaders.keys()]),
      staleUnlisted: new Set(unlisted.keys()),
      errors: errorsWithout(/^(leaders|unlisted)\//),
      pending: pendingNow(),
      version: version + 1,
    });
    staleEveryPage();
    staleEverySpecies();
  },

  invalidate(addrs) {
    if (addrs.length === 0) return;
    const owners = new Set(addrs.map(addrKey));
    dropReads((key) => owners.has(ownerOf(key)));
  },

  invalidateAll() {
    dropReads((key) => !key.startsWith(SCHEMA_PREFIX));
  },

  staleAllGovernments() {
    const { governments, version } = get();
    governmentReads.drop(governmentReads.pending());
    set({
      staleGovernments: new Set(governments.keys()),
      errors: errorsWithout(/^government\//),
      pending: pendingNow(),
      version: version + 1,
    });
  },

  clear() {
    for (const reads of ALL_READS) reads.clear();
    set({
      views: new Map(),
      sources: new Map(),
      schemas: new Map(),
      pages: new Map(),
      stalePages: new Set(),
      unlisted: new Map(),
      staleUnlisted: new Set(),
      stored: new Map(),
      staleStored: new Set(),
      leaders: new Map(),
      staleLeaders: new Set(),
      governments: new Map(),
      staleGovernments: new Set(),
      species: new Map(),
      staleSpecies: new Set(),
      empireSpecies: new Map(),
      staleEmpireSpecies: new Set(),
      knowledge: new Map(),
      staleKnowledge: new Set(),
      pending: new Set(),
      errors: new Map(),
      version: get().version + 1,
    });
  },
}));

/** Drops, or marks stale until its fresh read lands, each read whose key `stale` picks out. */
function dropReads(stale: (key: string) => boolean): void {
  const state = useEntityStore.getState();
  const views = new Map([...state.views].filter(([key]) => !stale(key)));
  const sources = new Map([...state.sources].filter(([key]) => !stale(key)));
  const { pages, unlisted, stored, leaders, governments, knowledge } = state;
  const staleRead = (key: (id: number) => string) => (id: number) => stale(key(id));
  const stalePages = staled(pages, state.stalePages, staleRead(planetPageKey));
  const staleUnlisted = staled(unlisted, state.staleUnlisted, staleRead(unlistedKey));
  const staleStored = staled(stored, state.staleStored, staleRead(storedKey));
  const staleLeaders = staled(leaders, state.staleLeaders, staleRead(leadersKey));
  const staleGovernments = staled(governments, state.staleGovernments, staleRead(governmentKey));
  const staleSpecies = staled(state.species, state.staleSpecies, staleRead(speciesKey));
  const staleEmpireSpecies = staled(
    state.empireSpecies,
    state.staleEmpireSpecies,
    staleRead(empireSpeciesKey),
  );
  const staleKnowledge = staled(knowledge, state.staleKnowledge, stale);
  const errors = new Map([...state.errors].filter(([key]) => !stale(key)));
  // A read already out would land on the pre-edit bytes: it is dropped, not cached.
  for (const reads of ALL_READS) reads.drop([...reads.pending()].filter(stale));
  useEntityStore.setState({
    views,
    sources,
    stalePages,
    staleUnlisted,
    staleStored,
    staleLeaders,
    staleGovernments,
    staleSpecies,
    staleEmpireSpecies,
    staleKnowledge,
    errors,
    pending: pendingNow(),
    version: state.version + 1,
  });
}

/** The key of the planet or empire `leader` is posted to, whose name their row shows; empty for any other. */
function postingKey({ posting }: LeaderView): string {
  if (posting === null || posting.id === null) return "";
  if (posting.kind === "planet") return addrKey({ kind: "planet", id: posting.id });
  if (posting.kind === "empire") return addrKey({ kind: "country", id: posting.id });
  return "";
}

/**
 * Every read of a `kind` cached or out: a wormhole is not filed under its system, nor a colony
 * under its planet, so any edit to a system or a planet drops them all.
 */
function readsOf(kind: "wormhole" | "colony", state: EntityState): EntityAddr[] {
  const owners = [
    ...state.views.keys(),
    ...state.sources.keys(),
    ...state.errors.keys(),
    ...state.pending,
  ].map(ownerOf);
  const ids = new Set(
    owners
      .filter((key) => key.startsWith(`${kind}:`))
      .map((key) => Number(key.slice(kind.length + 1))),
  );
  return [...ids].map((id): EntityAddr => ({ kind, id }));
}

/** Marks stale each body read alone in one of `systems`, whose star class its read resolves through. */
function staleAloneIn(systems: ReadonlySet<number>): void {
  const { unlisted, staleUnlisted, version } = useEntityStore.getState();
  const ids = [...unlisted].filter(([, read]) => read !== null && systems.has(read.id));
  if (ids.length === 0) return;
  const marked = new Set(staleUnlisted);
  for (const [id] of ids) marked.add(id);
  useEntityStore.setState({ staleUnlisted: marked, version: version + 1 });
}

/**
 * A page or lone body read already out does not say which system it is in, so any edit to a
 * system drops it.
 */
function dropPendingPages(): void {
  const pages = [...pageReads.pending(), ...unlistedReads.pending()];
  if (pages.length === 0) return;
  pageReads.drop(pageReads.pending());
  unlistedReads.drop(unlistedReads.pending());
  const { version } = useEntityStore.getState();
  useEntityStore.setState({ pending: pendingNow(), version: version + 1 });
}

/** The refusals held, without those of the reads `stale` picks out, which can then be asked again. */
function errorsWithout(stale: RegExp): Map<string, string> {
  return new Map([...useEntityStore.getState().errors].filter(([key]) => !stale.test(key)));
}

/** Marks every planet's page stale, and drops the page reads out. */
function staleEveryPage(): void {
  const { pages, version } = useEntityStore.getState();
  pageReads.drop(pageReads.pending());
  useEntityStore.setState({
    stalePages: new Set(pages.keys()),
    errors: errorsWithout(/^page\//),
    pending: pendingNow(),
    version: version + 1,
  });
}

/** Marks every species and every country's species stale, and drops the reads of them out. */
function staleEverySpecies(): void {
  const { species, empireSpecies, version } = useEntityStore.getState();
  speciesReads.drop(speciesReads.pending());
  empireSpeciesReads.drop(empireSpeciesReads.pending());
  useEntityStore.setState({
    staleSpecies: new Set(species.keys()),
    staleEmpireSpecies: new Set(empireSpecies.keys()),
    errors: errorsWithout(/^(species|peoples)\//),
    pending: pendingNow(),
    version: version + 1,
  });
}

/**
 * Marks what every country knows of the map stale, since it counts every system and body. What it
 * knows of some systems goes when the edit `moved` ids, which may now be other systems'.
 */
function staleEveryKnowledge(moved: boolean): void {
  const { knowledge: held, version } = useEntityStore.getState();
  const knowledge = new Map([...held].filter(([key]) => !moved || ofGalaxy(key)));
  knowledgeReads.drop(knowledgeReads.pending());
  useEntityStore.setState({
    errors: errorsWithout(/^knowledge\//),
    knowledge,
    staleKnowledge: new Set(knowledge.keys()),
    pending: pendingNow(),
    version: version + 1,
  });
}

/** Starts one read, unless the cache, a read in flight or a refusal already answers for it. */
function begin<A>(reads: KeyedReads<A, string>, ask: A, key: string, cached: boolean): void {
  const { errors, version } = useEntityStore.getState();
  if (cached || errors.has(key) || reads.asked(key)) return;
  void reads.read([ask]);
  useEntityStore.setState({ pending: pendingNow(), version: version + 1 });
}

function land(patch: Partial<EntityState>): void {
  const { version } = useEntityStore.getState();
  useEntityStore.setState({ ...patch, pending: pendingNow(), version: version + 1 });
}
