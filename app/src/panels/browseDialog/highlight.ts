/** The row a list shows highlighted: none while it is `unread`, or where it no longer lists it. */
export function shownHighlight<K extends string>(
  keys: readonly K[],
  highlighted: K | null,
  unread: boolean,
): K | null {
  return !unread && highlighted !== null && keys.includes(highlighted) ? highlighted : null;
}

/**
 * What a list highlights as it opens or the player narrows it to `keys`: the row `highlighted`
 * where it is among them, else the first, or null for none.
 */
export function fallbackHighlight<K extends string>(
  keys: readonly K[],
  highlighted: K | null,
): K | null {
  return shownHighlight(keys, highlighted, false) ?? keys[0] ?? null;
}
