import { useEffect, useState, type ReactNode } from "react";
import type { FlagLevel } from "../../../generated/FlagLevel";
import { flagTemplate } from "../../../lib/gameFlags";
import { hiddenContentLines } from "../../../lib/special";
import { useFlagStore } from "../../../store/flagStore";
import { useGameDataStore, useLoadedNow } from "../../../store/gameDataStore";
import { useT } from "../../../store/app/languageStore";
import { FilterField, FILTER_MIN } from "../../parts";

/** How many flags a block lists before the rest wait behind Show all. */
export const FLAGS_FOLDED = 12;

/** The lines a system's flags lead with: what galaxy generation hid there, one each. */
export function useHiddenContentLines(system: number): string[] {
  const kinds = useGameDataStore((s) => s.special.get(system)?.kinds);
  return hiddenContentLines(kinds ?? []);
}

/**
 * A list of flags past `FILTER_MIN`, narrowed by a filter field: the field, `null` for a shorter
 * list, and what it leaves, by the name `nameOf` reads.
 */
export function useFlagFilter<T>(
  flags: readonly T[],
  nameOf: (flag: T) => string,
): { field: ReactNode; listed: readonly T[] } {
  const t = useT();
  const [query, setQuery] = useState("");
  const needle = query.trim().toLowerCase();
  const listed =
    needle === "" ? flags : flags.filter((flag) => nameOf(flag).toLowerCase().includes(needle));
  const field =
    flags.length > FILTER_MIN ? (
      <FilterField
        label={t("flags.filter_label", { n: flags.length })}
        value={query}
        onChange={setQuery}
      />
    ) : null;
  return { field, listed };
}

/**
 * The first `FLAGS_FOLDED` of a longer list until Show all is pressed: the rows to list, and the
 * button that shows them all or fewer, `null` for a shorter list.
 */
export function useFolded<T>(listed: readonly T[]): { rows: readonly T[]; toggle: ReactNode } {
  const t = useT();
  const [all, setAll] = useState(false);
  const folds = listed.length > FLAGS_FOLDED;
  const rows = folds && !all ? listed.slice(0, FLAGS_FOLDED) : listed;
  const toggle = folds ? (
    <div className="edit-wide">
      <button type="button" className="link" onClick={() => setAll(!all)}>
        {all ? t("flags.show_fewer") : t("flags.show_all", { n: listed.length })}
      </button>
    </div>
  ) : null;
  return { rows, toggle };
}

/**
 * The catalogue template a flag of `level` was made from, once the level's templates are read:
 * `null` for a flag made from none.
 */
export function useFlagTemplates(level: FlagLevel): (name: string) => string | null {
  const ready = useGameDataStore((s) => s.status === "ready");
  const templates = useFlagStore((s) => s.templates.get(level));
  const requestTemplates = useFlagStore((s) => s.requestTemplates);
  const loaded = useLoadedNow();
  useEffect(() => {
    if (ready) requestTemplates(level);
  }, [ready, requestTemplates, level, loaded]);
  return (name) => (templates?.kind === "ready" ? flagTemplate(name, templates.value) : null);
}
