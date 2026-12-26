/**
 * Textures rendered by the Rust side, keyed like `TextureView.key`. A module-level cache rather
 * than a store: layers read it in their render path and redraw on `onTextures`.
 */
import type { Texture } from "pixi.js";
import { errorMessage, isSgfError } from "../../api/errors";
import { getTextures } from "../../api/gamedata";
import type { ModelPlacement } from "../../generated/ModelPlacement";
import type { TextureView } from "../../generated/TextureView";

export type TextureDecoder = (view: TextureView) => Promise<Texture>;

const BATCH = 100;
/** A portrait takes a third of a second to bake, so it is fetched on its own. */
const FETCHED_ALONE = /^portrait:/;

const cache = new Map<string, Texture | null>();
/** PNG data URLs of landed textures, for DOM elements such as tooltips. */
const urls = new Map<string, string>();
/** Where each landed `model:` sprite goes: its size in save units and its origin. */
const placements = new Map<string, ModelPlacement>();
const inflight = new Set<string>();
const listeners = new Set<(keys: string[]) => void>();
let queue: string[] = [];
let flush: ReturnType<typeof setTimeout> | null = null;
let generation = 0;
let decode: TextureDecoder = decodePng;

/** `undefined` when never requested or still loading, `null` when the key could not be rendered. */
export function getTexture(key: string): Texture | null | undefined {
  return cache.get(key);
}

/** Whether `key` was asked for and has neither landed nor been dropped by `clearTextures`. */
export function textureLoading(key: string): boolean {
  return inflight.has(key);
}

/** The landed texture as a PNG data URL, for an `<img>`; undefined until it lands. */
export function getTextureUrl(key: string): string | undefined {
  return urls.get(key);
}

/** Where a landed `model:` sprite goes; undefined until it lands, and for any other key. */
export function getModelPlacement(key: string): ModelPlacement | undefined {
  return placements.get(key);
}

/**
 * The PNG data URL of the first of `keys` that landed. A key still loading, or never asked for,
 * holds the answer back, so a later key never shows in the first one's place; a key that could
 * not be rendered is passed over.
 */
export function firstTextureUrl(keys: readonly string[]): string | undefined {
  for (const key of keys) {
    const url = urls.get(key);
    if (url !== undefined) return url;
    if (key !== "" && cache.get(key) === undefined) return undefined;
  }
  return undefined;
}

/**
 * Fetches the keys not yet known; every request made in the same macrotask goes out as one call,
 * but for a portrait, which holds up nothing asked for with it.
 */
export function requestTextures(keys: Iterable<string>): void {
  for (const key of keys) {
    if (cache.has(key) || inflight.has(key)) continue;
    inflight.add(key);
    queue.push(key);
  }
  if (queue.length > 0 && flush === null) flush = setTimeout(flushQueue, 0);
}

/** Called with the keys that settled (as a texture or as `null`) after each batch. */
export function onTextures(listener: (keys: string[]) => void): () => void {
  listeners.add(listener);
  return () => void listeners.delete(listener);
}

/**
 * Forgets every texture and frees its GPU memory. Listeners hear first, with every key that was
 * cached or on its way, so they ask again. No texture is destroyed, because PixiJS throws on a
 * sprite whose texture was. One only unloaded it uploads again, so a layer may keep the old
 * picture up until the new one lands.
 */
export function clearTextures(): void {
  generation++;
  if (flush !== null) clearTimeout(flush);
  flush = null;
  queue = [];
  const keys = [...cache.keys(), ...inflight];
  const dropped = [...cache.values()];
  inflight.clear();
  cache.clear();
  urls.clear();
  placements.clear();
  for (const listener of listeners) listener(keys);
  for (const texture of dropped) texture?.source.unload();
}

/** Replaces the PNG decoder; tests use it to keep PixiJS and `createImageBitmap` out of the loop. */
export function setTextureDecoder(decoder: TextureDecoder | null): void {
  decode = decoder ?? decodePng;
}

function flushQueue(): void {
  flush = null;
  const keys = queue.filter((key) => !FETCHED_ALONE.test(key));
  const alone = queue.filter((key) => FETCHED_ALONE.test(key));
  queue = [];
  for (const key of alone) void fetchBatch([key], generation);
  for (let i = 0; i < keys.length; i += BATCH)
    void fetchBatch(keys.slice(i, i + BATCH), generation);
}

/**
 * Whether a call that failed as a whole could have failed for one of its keys: a task that died
 * or a call that never came back, not a session or install the call lacks.
 */
function oneKeysFault(e: unknown): boolean {
  return !isSgfError(e) || e.kind === "io";
}

/**
 * Fetches `keys` in one call. A call that fails as a whole in a way one key could cause is asked
 * again key by key, so that key does not take every other key in the batch with it.
 */
async function fetchBatch(keys: string[], gen: number): Promise<void> {
  const views = await getTextures(keys).catch((e: unknown): TextureView[] | null =>
    keys.length > 1 && oneKeysFault(e)
      ? null
      : keys.map((key) => ({ key, width: 0, height: 0, png_base64: null, error: errorMessage(e) })),
  );
  if (views === null) {
    await Promise.all(keys.map((key) => fetchBatch([key], gen)));
    return;
  }
  const textures = await Promise.all(views.map(toTexture));
  if (gen !== generation) {
    for (const texture of textures) texture?.destroy(true);
    return;
  }
  const settled: string[] = [];
  views.forEach((view, i) => {
    cache.set(view.key, textures[i]);
    if (textures[i] && view.png_base64)
      urls.set(view.key, `data:image/png;base64,${view.png_base64}`);
    if (textures[i] && view.model) placements.set(view.key, view.model);
    settled.push(view.key);
  });
  for (const key of keys) inflight.delete(key);
  for (const listener of listeners) listener(settled);
}

async function toTexture(view: TextureView): Promise<Texture | null> {
  if (view.png_base64 === null || view.error !== null) return failed(view.key, view.error);
  return decode(view).catch((e: unknown) => failed(view.key, e));
}

const warned = new Set<string>();

function failed(key: string, error: unknown): null {
  if (!warned.has(key)) {
    warned.add(key);
    console.warn("texture", key, error);
  }
  return null;
}

async function decodePng(view: TextureView): Promise<Texture> {
  const { ImageSource, Texture } = await import("pixi.js");
  const text = atob(view.png_base64 ?? "");
  const bytes = new Uint8Array(text.length);
  for (let i = 0; i < text.length; i++) bytes[i] = text.charCodeAt(i);
  const bitmap = await createImageBitmap(new Blob([bytes], { type: "image/png" }));
  const source = new ImageSource({
    resource: bitmap,
    scaleMode: "linear",
    // A model is drawn far smaller than it was baked when zoomed out; WebGL 2 mips any size.
    autoGenerateMipmaps:
      view.model !== undefined || (isPowerOfTwo(bitmap.width) && isPowerOfTwo(bitmap.height)),
  });
  return new Texture({ source });
}

function isPowerOfTwo(n: number): boolean {
  return n > 0 && (n & (n - 1)) === 0;
}
