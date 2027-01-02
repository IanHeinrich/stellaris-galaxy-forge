import { useMemo } from "react";
import type { LeaderData } from "../../../../lib/leaders/leaders";
import { hasGameData, useGameDataStore } from "../../../../store/gameDataStore";
import { useT } from "../../../../store/app/languageStore";

/**
 * What the game data says of leaders. A component that reads it is drawn again as the names it
 * shows land, and in a new language.
 */
export function useLeaderData(): LeaderData {
  useT();
  useGameDataStore((s) => s.names);
  const ready = useGameDataStore(hasGameData);
  const classes = useGameDataStore((s) => s.leaderClasses);
  const seats = useGameDataStore((s) => s.councilPositions);
  const tiers = useGameDataStore((s) => s.leaderTiers);
  return useMemo(() => ({ ready, classes, seats, tiers }), [ready, classes, seats, tiers]);
}
