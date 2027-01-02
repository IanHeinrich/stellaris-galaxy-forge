import { useEffect, useRef, useSyncExternalStore } from "react";
import { firstTextureUrl, getTexture, onTextures, requestTextures } from "../lib/visual/textures";

/** Requests those of `keys` the cache knows nothing of. */
function requestMissing(keys: readonly string[]): void {
  const missing = keys.filter((key) => key !== "" && getTexture(key) === undefined);
  if (missing.length > 0) requestTextures(missing);
}

/**
 * The first of `keys` whose texture has landed, as a data URL for an `<img>`, waiting on a key
 * still loading before it tries the next; the keys not yet known are requested from the cache the
 * map uses, and the caller redraws when they settle.
 */
export function useTextureUrl(keys: readonly string[]): string | undefined {
  const latest = useRef(keys);
  useEffect(() => {
    latest.current = keys;
    requestMissing(keys);
  });

  // A picture that had failed or was on its way has no URL before a clear or after it, so nothing
  // renders again and the clear itself has to ask.
  useEffect(
    () =>
      onTextures((changed) => {
        if (latest.current.some((key) => changed.includes(key))) requestMissing(latest.current);
      }),
    [],
  );

  return useSyncExternalStore(onTextures, () => firstTextureUrl(keys));
}

/**
 * Which of `keys` to ask for: the first not known to fail, so the next is asked for only once
 * those before it have; -1 where none can be rendered.
 */
export function useFirstMakeable(keys: readonly string[]): number {
  return useSyncExternalStore(onTextures, () => keys.findIndex((key) => getTexture(key) !== null));
}

/** Whether `key` was asked for and could not be rendered. */
export function useTextureFailed(key: string): boolean {
  return useSyncExternalStore(onTextures, () => getTexture(key) === null);
}
