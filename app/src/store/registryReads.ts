import { useEffect } from "react";
import { documentCapabilities, supports } from "../lib/capabilities";
import type { Read } from "../lib/read";
import { useFileSessionStore } from "./fileSessionStore";
import { useGameDataStore } from "./gameDataStore";
import {
  needsOf,
  readFirstUse,
  type FirstUse,
  type FirstUseValue,
} from "./gameDataStore.registries";

/**
 * What the registry `name` holds, asked for while a component shows it and again once the game
 * data changes. It waits for as long as there is no game data, or the document has no use for it.
 */
export function useRegistry<N extends FirstUse>(name: N, wanted = true): Read<FirstUseValue<N>> {
  const used = useFileSessionStore((s) => supports(documentCapabilities(s), needsOf(name)));
  const loaded = useGameDataStore((s) => (s.status === "ready" ? s.version : null));
  const read = useGameDataStore((s) => s[name]) as Read<FirstUseValue<N>>;
  const waiting = read.kind === "waiting";
  useEffect(() => {
    if (wanted && used && waiting && loaded !== null) requestRegistry(name);
  }, [name, wanted, used, waiting, loaded]);
  return read;
}

/** `useRegistry` for a page rather than a picker: what the list held stays until it is read again. */
export function useShownRegistry<N extends FirstUse>(
  name: N,
  wanted = true,
): Read<FirstUseValue<N>> {
  const read = useRegistry(name, wanted);
  const held = useGameDataStore((s) => s.heldLists[name]) as Read<FirstUseValue<N>> | undefined;
  return read.kind === "waiting" ? (held ?? read) : read;
}

/** Reads the registry `name` unless it is here or on its way: after a failure, again. */
export function requestRegistry(name: FirstUse): void {
  void useGameDataStore.getState().request(name);
}

/** Resolves once the registry `name` is here or failed, or there is no game data to read it from. */
function settled(name: FirstUse): Promise<void> {
  const waits = () => {
    const state = useGameDataStore.getState();
    if (state.status !== "ready" || state[name].kind !== "waiting") return false;
    // A reload drops the read that was on its way.
    requestRegistry(name);
    return true;
  };
  return new Promise((resolve) => {
    if (!waits()) return resolve();
    const stop = useGameDataStore.subscribe(() => {
      if (waits()) return;
      stop();
      resolve();
    });
  });
}

/**
 * What the registry `name` holds, once it is read; rejects with why when it can't be. Without
 * game data the core is asked all the same, for the reason it gives.
 */
export async function registry<N extends FirstUse>(name: N): Promise<FirstUseValue<N>> {
  const held = () => useGameDataStore.getState()[name] as Read<FirstUseValue<N>>;
  if (held().kind === "failed") requestRegistry(name);
  await settled(name);
  const read = held().kind === "waiting" ? ((await readFirstUse(name)) as never)[name] : held();
  if (read.kind === "ready") return read.value;
  throw new Error(read.kind === "failed" ? read.message : name);
}
