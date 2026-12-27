import type { EmpireKind } from "../../../generated/EmpireKind";
import type { EntityAddr } from "../../../generated/EntityAddr";
import type { EntityKind } from "../../../generated/EntityKind";
import type { FieldSchema } from "../../../generated/FieldSchema";
import type { MessageRef } from "../../../generated/MessageRef";
import { NULL_ID } from "../../../generated/constants";
import { messageText } from "../../../lib/i18n";
import { entityName } from "../../../lib/names";
import { valueOf } from "../../../lib/read";
import { useDetailsStore } from "../../../store/detailsStore";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { labelled, openPlanet, refFor, useInspectorStore } from "../../../store/inspectorStore";
import { usePage } from "../../../store/pages/usePage";
import { useSystemBodyNamer } from "../../useBodyName";

const ROOT: readonly string[] = [];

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
  open(addr: EntityAddr, label: string | MessageRef): void;
}

export function useOpenEntity(): EntityOpener {
  const open = useInspectorStore((s) => s.open);
  const system = useRootSystem();
  return {
    opens: (addr) => addr.kind === "planet" || refFor(addr, system) !== null,
    open: (addr, label) => {
      const named = labelled(label);
      if (addr.kind === "planet") return openPlanet(addr.id, named.label);
      const ref = refFor(addr, system);
      if (ref !== null) open({ ref, ...named });
    },
  };
}

/**
 * What the save calls `addr`: empty while it is read, and null where it says nothing. Nothing is
 * read while it isn't `wanted`.
 */
export function useNameOf(addr: EntityAddr, wanted = true): string | null {
  const read = usePage("view", { addr, path: ROOT }, wanted);
  if (read.kind === "waiting") return "";
  const view = valueOf(read);
  if (view?.name == null) return null;
  const { kind, id } = addr;
  return entityName(kind, { id, name: view.name, name_key: messageText(view.label) });
}

/**
 * The names of the empires, systems and planets that facts link to, for a page on something in
 * `system`: empty for a planet of a system still being read, and null for anything else.
 */
export function useLinkName(system: number | null): (link: EntityAddr) => string | null {
  const countryName = useGalaxyStore((s) => s.countryName);
  const systemName = useGalaxyStore((s) => s.systemName);
  const bodyNamed = useSystemBodyNamer(system ?? NULL_ID);
  const reading = useDetailsStore(
    (s) =>
      system !== null && !s.details.has(system) && !s.failed.has(system) && !s.missing.has(system),
  );
  return ({ kind, id }) => {
    if (kind === "country") return countryName(id);
    if (kind === "system") return systemName(id);
    if (kind === "planet") return bodyNamed(id) ?? (reading ? "" : null);
    return null;
  };
}

/** The kind of empire save country `country` is; `null` until it is read, and where it can't be told. */
export function useEmpireKind(country: number): EmpireKind | null {
  return valueOf(usePage("government", country))?.kind ?? null;
}

/** What a kind's schema says of each field, by key; empty until it is read. */
export function useEntitySchema(kind: EntityKind): Map<string, FieldSchema> {
  const schema = valueOf(usePage("schema", kind));
  return new Map((schema?.fields ?? []).map((field) => [field.key, field]));
}
