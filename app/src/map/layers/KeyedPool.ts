/** Items by key. One let go of is hidden, and kept for the next key without an item of its own. */
export class KeyedPool<K, T extends { visible: boolean }> {
  private readonly shown = new Map<K, T>();
  private readonly spare: T[] = [];

  constructor(
    private readonly make: () => T,
    private readonly onRelease: (item: T, key: K) => void = () => {},
  ) {}

  get(key: K): T | undefined {
    return this.shown.get(key);
  }

  has(key: K): boolean {
    return this.shown.has(key);
  }

  /** The item of `key`, given one if it has none. */
  take(key: K): T {
    let item = this.shown.get(key);
    if (!item) {
      item = this.spare.pop() ?? this.make();
      item.visible = true;
      this.shown.set(key, item);
    }
    return item;
  }

  release(key: K): void {
    const item = this.shown.get(key);
    if (!item) return;
    this.shown.delete(key);
    item.visible = false;
    this.onRelease(item, key);
    this.spare.push(item);
  }

  /** Lets go of every item whose key `wanted` lacks. */
  keep(wanted: { has(key: K): boolean }): void {
    for (const key of this.shown.keys()) if (!wanted.has(key)) this.release(key);
  }

  clear(): void {
    for (const key of this.shown.keys()) this.release(key);
  }

  /** The key `item` is shown for now. */
  keyOf(item: T): K | undefined {
    for (const [key, shown] of this.shown) if (shown === item) return key;
    return undefined;
  }

  keys(): Iterable<K> {
    return this.shown.keys();
  }

  values(): Iterable<T> {
    return this.shown.values();
  }

  entries(): Iterable<[K, T]> {
    return this.shown.entries();
  }

  /** Hands over the spare items past `kept`, for their owner to destroy. */
  takeSpares(kept: number): T[] {
    return this.spare.splice(kept);
  }
}
