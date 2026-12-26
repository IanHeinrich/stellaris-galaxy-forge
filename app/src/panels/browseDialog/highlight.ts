/** The row a list shows highlighted: none while it is `unread`, or where it no longer lists it. */
export function shownHighlight<K extends string>(
  keys: readonly K[],
  highlighted: K | null,
  unread: boolean,
): K | null {
  return !unread && highlighted !== null && keys.includes(highlighted) ? highlighted : null;
}

/**
 * Where a list moves its highlight as it opens or the player narrows it: to the first row when the
 * highlighted one is not listed.
 */
export function fallbackHighlight<K extends string>(
  keys: readonly K[],
  highlighted: K | null,
): K | null {
  if (keys.length === 0) return null;
  return highlighted !== null && keys.includes(highlighted) ? null : keys[0];
}
