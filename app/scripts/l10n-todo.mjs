// What a translator works from: the keys one language is missing or has gone stale on, each
// with its English and, for a stale line, the translation that is now out of date.
import { checkLocale } from "./l10n-status.mjs";

/** Key to { english, current? } for every missing or stale key of `tag`, in key order. */
export function todoOf(tag, english, entries) {
  const { missing, stale } = checkLocale(tag, english, entries);
  const todo = {};
  for (const key of [...missing, ...stale].sort()) {
    todo[key] = stale.includes(key)
      ? { english: english[key], current: entries[key].text }
      : { english: english[key] };
  }
  return todo;
}

function show(message) {
  return typeof message === "string" ? message : JSON.stringify(message);
}

/** The list `todo` prints: a line per key with its English, and the old text of a stale one. */
export function formatTodo(tag, todo) {
  const keys = Object.keys(todo);
  if (keys.length === 0) return `${tag}: nothing to translate\n`;
  const stale = keys.filter((key) => "current" in todo[key]).length;
  const lines = [`${tag}: ${keys.length - stale} missing, ${stale} stale`];
  for (const key of keys) {
    lines.push(key, `  English: ${show(todo[key].english)}`);
    if ("current" in todo[key]) lines.push(`  Current: ${show(todo[key].current)}`);
  }
  return `${lines.join("\n")}\n`;
}
