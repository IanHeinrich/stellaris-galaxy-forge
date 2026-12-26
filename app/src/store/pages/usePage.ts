import { useEffect } from "react";
import type { InitializerDefinition } from "../../generated/InitializerDefinition";
import type { Read } from "../../lib/read";
import { hasGameData, useGameDataStore } from "../gameDataStore";
import { useT } from "../app/languageStore";
import type { AskOf, PageKind, ValueOf } from "./kinds";
import { heldPage, readOf, usePageStore } from "./pageStore";

/**
 * What a page reads of the open document: asked for the first time it is shown and again once
 * something made it stale, which keeps the last answer meanwhile. Nothing is asked for while it
 * isn't `wanted`.
 */
export function usePage<K extends PageKind>(
  kind: K,
  ask: AskOf<K>,
  wanted = true,
): Read<ValueOf<K>> {
  // A refusal is worded here, so it follows a change of language.
  useT();
  const held = usePageStore((s) => heldPage(s.held, kind, ask));
  useEffect(() => {
    if (wanted) usePageStore.getState().request(kind, ask);
  }, [kind, ask, held, wanted]);
  return readOf(held);
}

/**
 * Initializer `name`'s definition as the loaded game data has it; null for no name, and while no
 * game data is loaded.
 */
export function useInitializerDefinition(name: string): Read<InitializerDefinition> | null {
  const loaded = useGameDataStore(hasGameData);
  const wanted = loaded && name !== "";
  const read = usePage("definition", name, wanted);
  return wanted ? read : null;
}

/** Reads `ask` of `kind` again, for the button of a page that says it couldn't be read. */
export function retryPage<K extends PageKind>(kind: K, ask: AskOf<K>): () => void {
  return () => usePageStore.getState().retry(kind, ask);
}
