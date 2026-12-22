/** The last path component, for either separator. */
export function fileName(path: string | null): string {
  if (!path) return "";
  const i = Math.max(path.lastIndexOf("/"), path.lastIndexOf("\\"));
  return path.slice(i + 1);
}

/** Where a copy of `path` is offered: beside it, with " copy" before the extension. */
export function copyPath(path: string): string {
  return withSuffix(path, " copy");
}

/** Where a copy of a backup of `path` is offered: beside it, with " restored" before the extension. */
export function restoredPath(path: string): string {
  return withSuffix(path, " restored");
}

function withSuffix(path: string, suffix: string): string {
  return path.replace(/(\.[^.\\/]*)?$/, `${suffix}$1`);
}

/** Everything before the last path component, for either separator. */
export function folderOf(path: string): string {
  return path.slice(0, Math.max(path.lastIndexOf("/"), path.lastIndexOf("\\")));
}

/** A path as two of them are compared: forward slashes, no trailing one, lowercase. */
export function normalise(path: string): string {
  return path.replace(/\\/g, "/").replace(/\/+$/, "").toLowerCase();
}

/** Whether `a` and `b` are one path however each is written. */
export function samePath(a: string, b: string): boolean {
  return normalise(a) === normalise(b);
}

/** The last component of a normalised path, which is a folder's own name. */
export function lastSegment(path: string): string {
  return normalise(path).split("/").pop() ?? "";
}

/** Whether `path` is `root` itself or sits under it; an empty root holds nothing. */
export function isUnder(path: string, root: string): boolean {
  const under = normalise(path);
  const base = normalise(root);
  return base !== "" && (under === base || under.startsWith(`${base}/`));
}

/** `name` inside `dir`, with the separator `dir` already uses; a bare name when `dir` is empty. */
export function joinPath(dir: string, name: string): string {
  if (dir === "") return name;
  const separator = dir.includes("\\") ? "\\" : "/";
  return `${dir.replace(/[\\/]+$/, "")}${separator}${name}`;
}
