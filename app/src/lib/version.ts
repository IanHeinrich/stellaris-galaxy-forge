/** The number in a game version string, `"Cygnus v4.5.0"` -> `"4.5.0"`; null when it has none. */
export function versionNumber(version: string): string | null {
  return /\d+(?:\.\d+)+/.exec(version)?.[0] ?? null;
}

/** The version as a row names it, `"Pegasus v4.4.6"` -> `"v4.4.6"`; empty when it has no number. */
export function versionShort(version: string): string {
  const number = versionNumber(version);
  return number === null ? "" : `v${number}`;
}

/** Negative when `a` is the older version, numerically part by part, so 0.10.0 is after 0.9.0. */
export function compareVersions(a: string, b: string): number {
  const pa = a.split(".").map(Number);
  const pb = b.split(".").map(Number);
  for (let i = 0; i < Math.max(pa.length, pb.length); i++) {
    const d = (pa[i] ?? 0) - (pb[i] ?? 0);
    if (d !== 0) return d;
  }
  return 0;
}
