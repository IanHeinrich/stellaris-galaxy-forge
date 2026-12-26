import type { StarClassView } from "../../generated/StarClassView";
import { starClassNameKeys } from "../../lib/details/starClass";
import { valueOf } from "../../lib/read";
import { useRegistry } from "../../store/gameData/registryReads";
import { useNamed } from "../useNamed";

/**
 * The name of each of `choices` and of the bodies it is made of, by key. Two classes of one name
 * are told apart by the generator, as "Class O Star (sc_o)".
 */
export function useStarNames(choices: readonly StarClassView[]): (key: string) => string {
  const classes = valueOf(useRegistry("rolledStarClasses"));
  const named = useNamed(starClassNameKeys(choices));
  const names = new Map(classes?.map((c) => [c.key, c.label]));
  return (key) => names.get(key) ?? named(key);
}
