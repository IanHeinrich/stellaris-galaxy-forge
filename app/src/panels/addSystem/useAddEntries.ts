import { useMemo } from "react";
import type { PickSummary } from "../../generated/PickSummary";
import type { StarClassView } from "../../generated/StarClassView";
import { addGroups, type AddEntry, type AddGroup } from "../../lib/addSystemRows";
import { crisisVariantKeys, starClassLabel } from "../../lib/details/starClass";
import { offeredCounts, randomStarsLabel } from "../../lib/multiStar";
import { bothRead, valueOf, type Read } from "../../lib/read";
import type { SpecialEntry } from "../../lib/specialPicks";
import { useTextMemo } from "../../store/app/languageStore";
import { useCanEdit } from "../../store/fileSessionStore";
import { useGeneratorStore } from "../../store/gameData/generatorStore";
import { requestRegistry, useRegistry } from "../../store/gameData/registryReads";
import { useGameDataStore } from "../../store/gameDataStore";
import { useAddSystemStore } from "../../store/pickers/addSystemStore";
import { useRegularStar } from "../starPicker/useMoreStars";
import { useStarNames } from "../starPicker/useStarNames";
import { useStarClassLabel } from "../useStarClassLabel";

const NO_VIEWS: readonly StarClassView[] = [];
const NO_SPECIAL: readonly SpecialEntry[] = [];
const NO_ENTRIES: readonly AddEntry[] = [];

/** `entry` with each multiple star it lists named by its bodies, as the stars of the window are. */
function starNamed(entry: SpecialEntry, label: ReturnType<typeof useStarClassLabel>): SpecialEntry {
  const summary: PickSummary = {
    ...entry.pick.summary,
    star_classes: entry.pick.summary.star_classes.map((c) => ({
      ...c,
      name: label(c.key, c.name),
    })),
  };
  return entry.kind === "layout"
    ? { kind: "layout", pick: { ...entry.pick, summary } }
    : { kind: "cluster", pick: { ...entry.pick, summary } };
}

/** The stars a save's new system can have, and a random system of each star count; none in a scenario. */
function useStarEntries(offered: boolean): readonly AddEntry[] {
  const views = useGameDataStore((s) => s.starClasses);
  const rolled = valueOf(useRegistry("rolledStarClasses", offered));
  const arrangements = valueOf(useRegistry("arrangements", offered));
  const picks = valueOf(useGeneratorStore((s) => s.picks));
  const isRegular = useRegularStar("rolled");
  const choices = useMemo(
    () => (offered ? rolled?.flatMap((c) => views.get(c.key) ?? []) : undefined) ?? NO_VIEWS,
    [offered, rolled, views],
  );
  const named = useStarNames(choices);
  const labels = choices.map((view) => starClassLabel(view, named(view.key), named));
  return useTextMemo(() => {
    if (choices.length === 0) return NO_ENTRIES;
    const summaries = new Map(picks?.star_classes.map((p) => [p.key, p.summary]));
    const crises = crisisVariantKeys(views.values());
    return [
      ...choices.map((view, i): AddEntry => ({
        kind: "star",
        view,
        name: labels[i],
        summary: summaries.get(view.key),
        common: isRegular(view.key),
        crisis: crises.has(view.key),
      })),
      ...offeredCounts(arrangements).map((count): AddEntry => ({
        kind: "stars",
        count,
        name: randomStarsLabel(count),
      })),
    ];
    // By their words, as the names of each shown system's planets land in the same store.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [choices, views, picks, arrangements, isRegular, labels.join("\n")]);
}

/** The special systems, once read. */
export function useSpecialEntries(read: Read<SpecialEntry[]>): readonly SpecialEntry[] {
  const entries = valueOf(read) ?? NO_SPECIAL;
  const keys = useMemo(
    () => [...new Set(entries.flatMap((e) => e.pick.summary.star_classes.map((c) => c.key)))],
    [entries],
  );
  const label = useStarClassLabel(keys);
  const labels = keys.map((key) => label(key, "")).join("\n");
  return useMemo(
    () => entries.map((entry) => starNamed(entry, label)),
    // By its words, as the names of each shown system's planets land in the same store.
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [entries, labels],
  );
}

/**
 * The window's groups with their rows: a save's stars and special systems, and a scenario's special
 * systems alone. `read` says whether both lists are here, and `retry` asks again for one that isn't.
 */
export function useAddGroups(): { groups: AddGroup[]; read: Read<unknown>; retry: () => void } {
  const offered = useCanEdit("added_systems");
  const stars = useStarEntries(offered);
  const read = useAddSystemStore((s) => s.special);
  const special = useSpecialEntries(read);
  const rolled = useRegistry("rolledStarClasses", offered);
  const readSpecial = useAddSystemStore((s) => s.readSpecial);
  const pinned = useAddSystemStore((s) => s.pinned);
  const recent = useAddSystemStore((s) => s.recent);
  const types = useGameDataStore((s) => s.megastructureTypes);
  const groups = useTextMemo(
    () => addGroups([...stars, ...special], pinned, recent, types),
    [stars, special, pinned, recent, types],
  );
  return {
    groups,
    read: offered ? bothRead(rolled, read) : read,
    retry: () => {
      if (rolled.kind === "failed") requestRegistry("rolledStarClasses");
      if (read.kind === "failed") readSpecial();
    },
  };
}
