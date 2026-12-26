import { useMemo } from "react";
import { rolledAs } from "../../../../../lib/details/classList";
import { offeredAsks } from "../../../../../lib/details/spawnFacts";
import { valueOf } from "../../../../../lib/read";
import { classPickKey, useInspectorStore } from "../../../../../store/inspectorStore";
import { usePage } from "../../../../../store/pages/usePage";
import { summaryDataKeys, type BodyRead } from "../bodySources";
import { useClassList } from "./useClassList";

/** The class picked in a body page's class list, and the body as the page shows it. */
export interface ClassPreview {
  /** The class picked, where its class list still offers it; `null` for Any. */
  picked: string | null;
  /** Picks a class, or Any for `null` or the class already picked. */
  pick(className: string | null): void;
  /** The body as that class once what it rolls as it is read, else as it is. */
  read: BodyRead;
  /** What it rolls as the picked class is still being read. */
  busy: boolean;
  /** Why what it rolls as the picked class could not be read. */
  error: string | null;
}

/** The class picked in body `read`'s class list, and what the body rolls as it. */
export function useClassPreview(read: BodyRead): ClassPreview {
  const system = read.details.id;
  const body = read.summary.id;
  const stored = useInspectorStore((s) => s.classPicks[classPickKey(system, body)] ?? null);
  const list = useClassList(read);
  const offered = offeredAsks(list?.asks ?? []);
  const picked = stored !== null && offered.includes(stored) ? stored : null;
  const answer = usePage("classRolls", { system, body, className: picked ?? "" }, picked !== null);
  const rolls = picked === null ? null : valueOf(answer);
  const shown = useMemo(() => {
    if (rolls === null || read.summary.spawn === undefined) return read;
    const summary = rolledAs(read.summary, rolls);
    return { ...read, summary, dataKeys: summaryDataKeys(summary), pickedClass: rolls.class };
  }, [read, rolls]);
  return {
    picked,
    pick: (className) => useInspectorStore.getState().pickClass(system, body, className),
    read: shown,
    busy: picked !== null && answer.kind === "waiting",
    error: picked !== null && answer.kind === "failed" ? answer.message : null,
  };
}
