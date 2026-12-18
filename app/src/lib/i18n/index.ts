import { ENGLISH_TAG, type Catalogue } from "./catalogue";
import { ENGLISH, type MessageKey } from "./english";
import { formatMessage, unfilled } from "./format";
import type { Message, MessageArgs, MessageRef } from "./format";
import { PSEUDO, pseudoMessage } from "./pseudo";

export type { MessageKey } from "./english";
export type { Message, MessageArg, MessageArgs, MessageList, MessageRef } from "./format";

const english: Readonly<Record<string, Message>> = ENGLISH;

/** The text shown now: the locale's tag and its translation, null for English and the pseudo locale. */
let shown: { tag: string; catalogue: Catalogue | null } = { tag: ENGLISH_TAG, catalogue: null };
const pseudoCache = new Map<string, Message>();
const listeners = new Set<() => void>();

/** The message `key` names in the text shown, English where the translation has none. */
function lookup(key: string): Message | undefined {
  const source = english[key];
  if (shown.tag === PSEUDO && source !== undefined) {
    let pseudo = pseudoCache.get(key);
    if (pseudo === undefined) {
      pseudo = pseudoMessage(source);
      pseudoCache.set(key, pseudo);
    }
    return pseudo;
  }
  return shown.catalogue?.get(key) ?? source;
}

/** The messages whose braces the player reads, rather than an argument in their place. */
const SHOWS_BRACES: readonly string[] = ["edits.editor.args_hint"];

/** Formats `key` in the language shown. In a test, a placeholder with no argument is an error. */
function format(key: string, args: MessageArgs | undefined): string {
  if (import.meta.env.MODE === "test" && !SHOWS_BRACES.includes(key)) {
    const missing = unfilled(lookup, key, args);
    if (missing.length > 0) throw new Error(`No argument for ${missing.join(", ")}`);
  }
  return formatMessage(lookup, key, args, formatLocale());
}

/**
 * The message `key` names in the language shown, with `args` inserted: `{name}` takes
 * `args.name`, a plural message picks its form on `args.n`. Usable anywhere; a component reads it
 * through `useT` so a change of language draws it again.
 */
export function t(key: MessageKey, args?: MessageArgs): string {
  return format(key, args);
}

/**
 * What a label shows: a message, or text already in the language shown, such as a name the game
 * or the save gives. A label never holds a key as text, so `t` is never handed a name.
 */
export type Wording = { label: MessageKey } | { text: string };

/** `wording` as text, in the language shown. */
export function wordingText(wording: Wording): string {
  return "label" in wording ? t(wording.label) : wording.text;
}

/** Whether the message `key` names is a whole sentence, which its English says with a full stop. */
export function isSentence(key: string): boolean {
  const source = english[key];
  return typeof source === "object" ? source.other.endsWith(".") : source?.endsWith(".") === true;
}

/** A message to insert as another's argument, or to format later with `messageText`. */
export function msg(key: MessageKey, args?: MessageArgs): MessageRef {
  return args === undefined ? { key } : { key, args };
}

/** A message sent as `{ key, args }`, as Rust sends one, in the language shown. */
export function messageText(message: MessageRef): string {
  return format(message.key, message.args);
}

/** The locale numbers, plurals and lists follow: the one whose text shows, English for the pseudo one. */
export function formatLocale(): string {
  return shown.tag === PSEUDO ? ENGLISH_TAG : shown.tag;
}

/** The locale `Intl` takes in the text shown, or `english` while it is English, which pins its own. */
export function intlLocale<T extends string | undefined>(english: T): string | T {
  const locale = formatLocale();
  return locale === ENGLISH_TAG ? english : locale;
}

/** The locale whose text shows now. */
export function shownLocale(): string {
  return shown.tag;
}

/** Shows the locale `tag`'s text from `catalogue`, and tells every listener. */
export function showText(tag: string, catalogue: Catalogue | null): void {
  if (shown.tag === tag && shown.catalogue === catalogue) return;
  shown = { tag, catalogue };
  for (const listener of listeners) listener();
}

/** Called whenever the text shown changes, as the map's labels need to redraw it. */
export function onTextChange(listener: () => void): () => void {
  listeners.add(listener);
  return () => void listeners.delete(listener);
}
