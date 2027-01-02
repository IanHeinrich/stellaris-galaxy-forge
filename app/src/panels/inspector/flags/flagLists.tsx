import { useEffect } from "react";
import type { FlagLevel } from "../../../generated/FlagLevel";
import { flagTemplate } from "../../../lib/gameFlags";
import { t } from "../../../lib/i18n";
import { hiddenContentLines } from "../../../lib/special";
import { useFlagStore } from "../../../store/flagStore";
import { useGameDataStore, useLoadedNow } from "../../../store/gameDataStore";
import type { ListFilter } from "../InspectorList";
import { byText } from "../listFilter";

/** The lines a system's flags lead with: what galaxy generation hid there, one each. */
export function useHiddenContentLines(system: number): string[] {
  const kinds = useGameDataStore((s) => s.special.get(system)?.kinds);
  return hiddenContentLines(kinds ?? []);
}

/** The filter of a list of `flags`, by the name `nameOf` reads. */
export function flagFilter<T>(flags: readonly T[], nameOf: (flag: T) => string): ListFilter<T> {
  return {
    label: t("flags.filter_label", { n: flags.length }),
    pick: byText((flag) => [nameOf(flag)]),
  };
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
