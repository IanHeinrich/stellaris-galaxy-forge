import { useMemo } from "react";
import { valueOf } from "../../../../../lib/read";
import { useCanEdit } from "../../../../../store/fileSessionStore";
import { useShownRegistry } from "../../../../../store/registryReads";

/**
 * The file the install defines initializer `name` in, where the open document reads scripts and
 * the loaded game data has it; `null` otherwise.
 */
export function useInitializerFile(name: string): string | null {
  const scripted = useCanEdit("scripts");
  const initializers = valueOf(useShownRegistry("initializers", scripted));

  return useMemo(
    () =>
      scripted && name !== "" ? (initializers?.find((e) => e.name === name)?.source ?? null) : null,
    [scripted, initializers, name],
  );
}
