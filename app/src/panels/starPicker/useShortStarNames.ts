import { shortStarNames } from "../../lib/multiStar";
import { valueOf } from "../../lib/read";
import { useGameDataStore } from "../../store/gameDataStore";
import { useSingleStarClasses } from "../useSingleStarClasses";

/**
 * Names each star body of `keys` as the star slots do, `named` giving its whole name. One the
 * install's list of star types lacks, as every one does in a scenario, is shortened among `keys`.
 */
export function useShortStarNames(
  keys: readonly string[],
  named: (key: string) => string,
): (key: string) => string {
  const singles = useSingleStarClasses();
  const listed = valueOf(useGameDataStore((s) => s.starTypes)) ?? [];
  const known = new Set(listed.map((type) => type.key));
  const asked = [...new Set(keys)].map((key) => {
    const usual = (singles.get(key)?.spawn_odds ?? 0) > 0;
    return { key, name: named(key), usual, effects: false };
  });
  const short = shortStarNames(listed, true);
  const among = shortStarNames(asked, true);
  return (key) => (known.has(key) ? short(key) : among(key));
}
