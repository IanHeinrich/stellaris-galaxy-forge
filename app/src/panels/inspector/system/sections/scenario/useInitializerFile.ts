import { valueOf } from "../../../../../lib/read";
import { useCanEdit } from "../../../../../store/fileSessionStore";
import { useShownRegistry } from "../../../../../store/gameData/registryReads";

/**
 * The file the install defines initializer `name` in, where the open document reads scripts and
 * the loaded game data has it; `null` otherwise.
 */
export function useInitializerFile(name: string): string | null {
  const scripted = useCanEdit("scripts");
  const find = valueOf(useShownRegistry("initializers", scripted));
  if (!scripted || name === "") return null;
  return find?.((e) => e.name === name)?.source ?? null;
}
