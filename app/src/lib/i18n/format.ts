/**
 * The app's message format: `{name}` inserts an argument, and a plural message is an object of
 * CLDR plural categories chosen on the argument `n`. Rust sends `{ key, args }` in the same shape,
 * so its English formatter and this one run the cases in `formatCases.json`.
 */

/** A message with a count: one text per CLDR plural category the language uses, `other` always. */
export type PluralMessage = Partial<Record<Intl.LDMLPluralRule, string>> & { other: string };

export type Message = string | PluralMessage;

/** A message by its key, with its arguments: what an argument holds to insert another message. */
export interface MessageRef {
  key: string;
  args?: MessageArgs;
}

/** A string goes in as written, a number in the locale's digits, a message formatted in turn. */
export type MessageArg = string | number | MessageRef;

export type MessageArgs = Readonly<Record<string, MessageArg>>;

/** The message `key` names in the language shown, or undefined for a key nobody wrote. */
export type Lookup = (key: string) => Message | undefined;

const PLACEHOLDER = /\{([A-Za-z0-9_]+)\}/g;

/** The names `message` inserts, in order, each once. */
export function placeholders(message: Message): string[] {
  const texts = typeof message === "string" ? [message] : Object.values(message);
  const names = texts.flatMap((text) => [...text.matchAll(PLACEHOLDER)].map((m) => m[1]));
  return [...new Set(names)].sort();
}

const numberFormats = new Map<string, Intl.NumberFormat>();
const pluralRules = new Map<string, Intl.PluralRules>();

function cached<T>(cache: Map<string, T>, locale: string, make: () => T): T {
  let made = cache.get(locale);
  if (made === undefined) {
    made = make();
    cache.set(locale, made);
  }
  return made;
}

/** `1600` → `1,600` in `locale`'s digits and grouping. */
export function formatNumber(n: number, locale: string): string {
  return cached(numberFormats, locale, () => new Intl.NumberFormat(locale)).format(n);
}

/** The CLDR category `n` falls in for `locale`. */
export function pluralCategory(n: number, locale: string): Intl.LDMLPluralRule {
  return cached(pluralRules, locale, () => new Intl.PluralRules(locale)).select(n);
}

/** The text of `message` that suits `args`: its category for `n` when it is a plural message. */
function chosen(message: Message, args: MessageArgs | undefined, locale: string): string {
  if (typeof message === "string") return message;
  const n = args?.n;
  if (typeof n !== "number") return message.other;
  return message[pluralCategory(n, locale)] ?? message.other;
}

function formatArg(arg: MessageArg, lookup: Lookup, locale: string): string {
  if (typeof arg === "string") return arg;
  if (typeof arg === "number") return formatNumber(arg, locale);
  return formatMessage(lookup, arg.key, arg.args, locale);
}

/**
 * The message `key` names, with `args` inserted. A placeholder with no argument stays as written,
 * so the gap shows; a key with no message reads as the key.
 */
export function formatMessage(
  lookup: Lookup,
  key: string,
  args: MessageArgs | undefined,
  locale: string,
): string {
  const message = lookup(key);
  if (message === undefined) return key;
  return chosen(message, args, locale).replace(PLACEHOLDER, (whole, name: string) => {
    const arg = args?.[name];
    return arg === undefined ? whole : formatArg(arg, lookup, locale);
  });
}
