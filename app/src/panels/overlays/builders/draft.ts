/** `draft`, what is chosen over `current`, with `part` chosen too, less what is as `current` has it. */
export function chosen<T extends object>(
  draft: Partial<T>,
  part: Partial<T>,
  current: T,
): Partial<T> {
  const next = { ...draft, ...part };
  for (const key of Object.keys(next) as (keyof T)[]) {
    if (next[key] === current[key]) delete next[key];
  }
  return next;
}
