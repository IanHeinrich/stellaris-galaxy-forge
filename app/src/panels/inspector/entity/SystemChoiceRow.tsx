import { useMemo, type ReactNode } from "react";
import { jumpsFrom, jumpsText, nearestFirst } from "../../../lib/planetMove";
import type { Sends } from "../../../lib/knownProblems";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { useT } from "../../../store/languageStore";
import { ComboEditRow, type ComboItem } from "../../ComboField";

/**
 * A System row that moves what stands in `system` to one of `targets`, picked by name, nearest
 * first. What stands in none reads `place`, and is offered them by name. Each row names the
 * system's owner, after its `mark`.
 */
export function SystemChoiceRow({
  sends,
  system,
  place = "",
  targets,
  title,
  disabledReason,
  mark,
  note,
  onSought,
  onPick,
}: {
  sends: Sends;
  system: number | null;
  place?: string;
  /** The systems offered; the same array while they are the same systems. */
  targets: readonly number[];
  title: string;
  disabledReason?: string;
  /** What stands before the owner of system `id`. */
  mark?: (id: number) => ReactNode;
  /** What the field says of the highlighted system, or of none while its list is closed. */
  note?: (id: number | null) => ReactNode;
  onSought?: () => void;
  onPick: (system: number) => void;
}) {
  const t = useT();
  const systems = useGalaxyStore((s) => s.systems);
  const systemName = useGalaxyStore((s) => s.systemName);
  const countryName = useGalaxyStore((s) => s.countryName);
  const jumps = useMemo(
    () => (system === null ? new Map<number, number>() : jumpsFrom(systems, system)),
    [systems, system],
  );
  const order = useMemo(() => {
    if (system === null) {
      return [...targets].sort((a, b) => systemName(a).localeCompare(systemName(b)));
    }
    const here = systems.get(system);
    const distance = (to: number) => {
      const there = systems.get(to);
      return here === undefined || there === undefined
        ? Number.POSITIVE_INFINITY
        : Math.hypot(there.x - here.x, there.y - here.y);
    };
    return nearestFirst(targets, jumps, distance);
  }, [targets, systems, system, systemName, jumps]);
  const items: ComboItem[] = order.map((to) => {
    const owner = systems.get(to)?.owner ?? null;
    const hops = jumps.get(to);
    return {
      key: String(to),
      label: systemName(to),
      detail: (
        <>
          {mark?.(to)}
          {owner === null ? t("entity.system_field.no_owner") : countryName(owner)}
        </>
      ),
      aside: hops === undefined ? undefined : jumpsText(hops),
    };
  });
  return (
    <ComboEditRow
      label={t("core.field.system")}
      sends={sends}
      value={system === null ? place : systemName(system)}
      items={items}
      disabledReason={disabledReason}
      title={title}
      more={t("entity.system_field.more")}
      empty={t("entity.system_field.empty")}
      note={note && ((active) => note(active === null ? null : Number(active.key)))}
      onSought={onSought}
      onPick={(key) => onPick(Number(key))}
    />
  );
}
