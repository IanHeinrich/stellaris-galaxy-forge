import { useEffect } from "react";
import type { EmpireKind } from "../../../generated/EmpireKind";
import type { EmpireSpecies } from "../../../generated/EmpireSpecies";
import type { EntityAddr } from "../../../generated/EntityAddr";
import type { EntityKind } from "../../../generated/EntityKind";
import type { EntitySchema } from "../../../generated/EntitySchema";
import type { EntitySource } from "../../../generated/EntitySource";
import type { EntityView } from "../../../generated/EntityView";
import type { FieldSchema } from "../../../generated/FieldSchema";
import type { GovernmentView } from "../../../generated/GovernmentView";
import type { LeaderView } from "../../../generated/LeaderView";
import type { MapKnowledge } from "../../../generated/MapKnowledge";
import type { PlanetPage } from "../../../generated/PlanetPage";
import type { ResourceAmount } from "../../../generated/ResourceAmount";
import {
  addrKey,
  knowledgeKey,
  leadersKey,
  planetPageKey,
  speciesKey,
  useEntityStore,
  viewKey,
  type SpeciesRead,
} from "../../../store/entityStore";
import { openPlanet, refFor, useInspectorStore } from "../../../store/inspectorStore";

/** The system the stack is rooted in: what a station drill needs and the map keeps selected. */
export function useRootSystem(): number | null {
  return useInspectorStore((s) => {
    const root = s.stack[0]?.ref;
    return root !== undefined && root.kind === "system" ? root.id : null;
  });
}

/** Drilling onto an entity, keeping the map where it is. */
export interface EntityOpener {
  /** Whether a drill onto `addr` has anywhere to go from where the stack stands. */
  opens(addr: EntityAddr): boolean;
  open(addr: EntityAddr, label: string): void;
}

export function useOpenEntity(): EntityOpener {
  const open = useInspectorStore((s) => s.open);
  const system = useRootSystem();
  return {
    opens: (addr) => addr.kind === "planet" || refFor(addr, system) !== null,
    open: (addr, label) => {
      if (addr.kind === "planet") return openPlanet(addr.id, label);
      const ref = refFor(addr, system);
      if (ref !== null) open({ ref, label });
    },
  };
}

/** A read the inspector is waiting on, has been answered, or has been refused. */
export interface Read<T> {
  value: T | undefined;
  error: string | undefined;
}

/** One level of an entity, asked for the first time it is shown and again once an edit has dropped it. */
export function useEntityView(addr: EntityAddr, path: readonly string[]): Read<EntityView> {
  const key = viewKey(addr, path);
  const request = useEntityStore((s) => s.request);
  const value = useEntityStore((s) => s.views.get(key));
  const error = useEntityStore((s) => s.errors.get(key));
  const version = useEntityStore((s) => s.version);
  useEffect(() => request(addr, path), [request, addr, path, version]);
  return { value, error };
}

export function useEntitySource(addr: EntityAddr): Read<EntitySource> {
  const key = addrKey(addr);
  const request = useEntityStore((s) => s.requestSource);
  const value = useEntityStore((s) => s.sources.get(key));
  const error = useEntityStore((s) => s.errors.get(`source/${key}`));
  const version = useEntityStore((s) => s.version);
  useEffect(() => request(addr), [request, addr, version]);
  return { value, error };
}

/**
 * A save body's page, asked for the first time it is shown and again once an edit, undo or redo
 * to its system has dropped it.
 */
export function usePlanetPage(id: number): Read<PlanetPage> {
  const request = useEntityStore((s) => s.requestPlanetPage);
  const value = useEntityStore((s) => s.pages.get(id));
  const error = useEntityStore((s) => s.errors.get(planetPageKey(id)));
  const version = useEntityStore((s) => s.version);
  useEffect(() => request(id), [request, id, version]);
  return { value, error };
}

/**
 * What save country `id` has of each resource, `null` for one that keeps none: asked for the first
 * time it is shown and again once an edit, undo or redo to the country has made it stale.
 */
export function useStoredResources(id: number): ResourceAmount[] | null | undefined {
  const request = useEntityStore((s) => s.requestStored);
  const version = useEntityStore((s) => s.version);
  useEffect(() => request(id), [request, id, version]);
  return useEntityStore((s) => s.stored.get(id));
}

/** The leaders save country `country` owns, asked for again as its stored resources are. */
export function useLeaders(country: number): Read<LeaderView[]> {
  const request = useEntityStore((s) => s.requestLeaders);
  const version = useEntityStore((s) => s.version);
  const value = useEntityStore((s) => s.leaders.get(country));
  const error = useEntityStore((s) => s.errors.get(leadersKey(country)));
  useEffect(() => request(country), [request, country, version]);
  return { value, error };
}

/**
 * Save country `country`'s government, `null` for one without any: asked for again as its stored
 * resources are, and when the game data changes.
 */
export function useGovernment(country: number): GovernmentView | null | undefined {
  const request = useEntityStore((s) => s.requestGovernment);
  const version = useEntityStore((s) => s.version);
  useEffect(() => request(country), [request, country, version]);
  return useEntityStore((s) => s.governments.get(country));
}

/** The kind of empire save country `country` is; `null` until it is read, and where it can't be told. */
export function useEmpireKind(country: number): EmpireKind | null {
  return useGovernment(country)?.kind ?? null;
}

/** Save species `id`, asked for again after any edit that can change it or its pops. */
export function useSpecies(id: number): Read<SpeciesRead> {
  const request = useEntityStore((s) => s.requestSpecies);
  const version = useEntityStore((s) => s.version);
  const value = useEntityStore((s) => s.species.get(id));
  const error = useEntityStore((s) => s.errors.get(speciesKey(id)));
  useEffect(() => request(id), [request, id, version]);
  return { value, error };
}

/** The species of save country `country`'s pops, asked for again as a species is. */
export function useEmpireSpecies(country: number): EmpireSpecies[] | undefined {
  const request = useEntityStore((s) => s.requestEmpireSpecies);
  const version = useEntityStore((s) => s.version);
  useEffect(() => request(country), [request, country, version]);
  return useEntityStore((s) => s.empireSpecies.get(country));
}

/**
 * What save country `country` knows of the galaxy, or of `systems` alone: asked for again as its
 * stored resources are, and after an edit to any system.
 */
export function useMapKnowledge(
  country: number,
  systems: readonly number[] | null = null,
): Read<MapKnowledge> {
  const key = knowledgeKey(country, systems);
  const request = useEntityStore((s) => s.requestKnowledge);
  const version = useEntityStore((s) => s.version);
  const value = useEntityStore((s) => s.knowledge.get(key));
  const error = useEntityStore((s) => s.errors.get(key));
  useEffect(() => request(country, systems), [request, country, systems, version]);
  return { value, error };
}

/** A kind's schema, which crosses IPC once and then answers every entity of that kind. */
export function useEntitySchema(kind: EntityKind): Map<string, FieldSchema> {
  const request = useEntityStore((s) => s.requestSchema);
  const schema = useEntityStore((s) => s.schemas.get(kind));
  useEffect(() => request(kind), [request, kind]);
  return fieldsOf(schema);
}

function fieldsOf(schema: EntitySchema | undefined): Map<string, FieldSchema> {
  return new Map((schema?.fields ?? []).map((field) => [field.key, field]));
}
