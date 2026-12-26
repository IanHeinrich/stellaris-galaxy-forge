import type { EmpireKind } from "../../../generated/EmpireKind";
import type { EntityAddr } from "../../../generated/EntityAddr";
import type { EntityKind } from "../../../generated/EntityKind";
import type { FieldSchema } from "../../../generated/FieldSchema";
import type { MessageRef } from "../../../generated/MessageRef";
import { valueOf } from "../../../lib/read";
import { labelled, openPlanet, refFor, useInspectorStore } from "../../../store/inspectorStore";
import { usePage } from "../../../store/pages/usePage";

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

/** The kind of empire save country `country` is; `null` until it is read, and where it can't be told. */
export function useEmpireKind(country: number): EmpireKind | null {
  return valueOf(usePage("government", country))?.kind ?? null;
}

/** What a kind's schema says of each field, by key; empty until it is read. */
export function useEntitySchema(kind: EntityKind): Map<string, FieldSchema> {
  const schema = valueOf(usePage("schema", kind));
  return new Map((schema?.fields ?? []).map((field) => [field.key, field]));
}
