/** A list's filter by any of the texts `textsOf` reads from an item. */
export function byText<T>(
  textsOf: (item: T) => readonly string[],
): (items: readonly T[], query: string) => readonly T[] {
  return (items, query) => {
    const needle = query.trim().toLowerCase();
    return items.filter((item) =>
      textsOf(item).some((text) => text.toLowerCase().includes(needle)),
    );
  };
}
