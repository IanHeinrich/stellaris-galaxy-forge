import type { ReactNode } from "react";
import type { SpawnPool } from "../../../../../generated/SpawnPool";
import { classSuitedValue } from "../../../../../lib/details/scenarioValues";
import { NEUTRAL_BAR, oddsRows } from "../../../../../lib/details/oddsBars";
import type { BodyNoun } from "../../../../../lib/details/nounMessages";
import {
  CLASS_SUITED,
  classSuitedHint,
  mergedByName,
  poolPicks,
  poolTitle,
  type PoolPick,
} from "../../../../../lib/details/spawnFacts";
import { useT } from "../../../../../store/app/languageStore";
import { richMessage } from "../../../../richMessage";
import { DependsOnClass, Hinted, Rolled, StateValue } from "../../../states";
import { OddsList } from "../../picker/OddsBar";
import { useFeatureNamer } from "./useFeatureNamer";
import { listed } from "../../../../../lib/text";

/** The most feature names listed where none of their odds are known; the rest show as a count. */
const MOST_FEATURE_NAMES = 8;

/**
 * Planet features the roll can give, each name once and likeliest first: a bar for each whose
 * chance is known, or where none is, the names in one line, after a line saying the class decides
 * unless a class is `picked`. More than a few names are cut to a count that has the whole list in
 * its card.
 */
export function FeaturePool({ picks, picked }: { picks: readonly PoolPick[]; picked: boolean }) {
  const t = useT();
  const named = useFeatureNamer();
  const merged = mergedByName(picks, named);
  if (merged.every((pick) => pick.chance === null)) {
    const names = merged.map((pick) => pick.name);
    const cut = names.length - MOST_FEATURE_NAMES;
    return (
      <>
        {!picked && <DependsOnClass />}
        <div className="pl-pool-names">
          {cut > 0
            ? richMessage(
                "entity.pools.names_and_more",
                {
                  more: (
                    <Hinted label={t("entity.pools.all_features")} hint={listed(names, "comma")}>
                      {t("entity.pools.more", { n: cut })}
                    </Hinted>
                  ),
                },
                { names: listed(names.slice(0, MOST_FEATURE_NAMES), "comma") },
              )
            : listed(names, "comma")}
        </div>
      </>
    );
  }
  const rows = oddsRows(
    merged.map((p) => ({ key: p.key, share: p.chance })),
    () => NEUTRAL_BAR,
  );
  return <OddsList rows={rows.map((row, i) => ({ row, name: merged[i].name }))} />;
}

/**
 * After the rows a scenario body's initializer states, what its own roll can give it, likeliest
 * first: nothing where it rolls none, and why where the class it rolls decides. `body` shows the
 * picks, and `tail` counts them as they show.
 */
export function PoolLines({
  pool,
  stated,
  noun,
  tail,
  body,
}: {
  pool: SpawnPool | undefined;
  stated: number;
  /** What the page calls the body, for the cards. */
  noun: BodyNoun;
  /** The line's tail after "Can roll ·". */
  tail: (picks: PoolPick[]) => string;
  body: (picks: PoolPick[]) => ReactNode;
}) {
  const t = useT();
  if (pool === undefined || pool.state === "fixed") return null;
  if (pool.state === "unknown") {
    return (
      <div className="pl-sub-head">
        <Hinted label={t(CLASS_SUITED)} hint={classSuitedHint(noun)}>
          <StateValue value={classSuitedValue()} />
        </Hinted>
      </div>
    );
  }
  const picks = poolPicks(pool);
  if (picks.length === 0) return null;
  return (
    <>
      <div className="pl-sub-head">
        <Rolled />
        {poolTitle(stated, tail(picks))}
      </div>
      {body(picks)}
    </>
  );
}
