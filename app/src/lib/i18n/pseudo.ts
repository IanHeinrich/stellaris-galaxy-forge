import type { Message } from "./format";

/** The development locale's tag: English accented and padded, to find text not yet behind a key. */
export const PSEUDO = "pseudo";

const ACCENTED: Record<string, string> = Object.fromEntries(
  [..."abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ"].map((c, i) => [
    c,
    [..."àƀçðéƒĝĥîĵķļɱñöþǫŕšŧûṽŵẋýžÅƁÇÐÉƑĜĤÎĴĶĻṀÑÖÞǪŔŠŦÛṼŴẊÝŽ"][i],
  ]),
);

/** Lengthens text by about this much, as a long translation would. */
const PADDING = 0.4;

/** `Open {name}` → `[Öþéñ {name}~~~~]`: letters accented outside placeholders, padded, bracketed. */
function pseudoText(text: string): string {
  const accented = text
    .split(/(\{[A-Za-z0-9_]+\})/)
    .map((part, i) => (i % 2 === 1 ? part : part.replace(/[A-Za-z]/g, (c) => ACCENTED[c])))
    .join("");
  return `[${accented}${"~".repeat(Math.ceil(text.length * PADDING))}]`;
}

/** `message` in the pseudo locale, each category of a plural message on its own. */
export function pseudoMessage(message: Message): Message {
  if (typeof message === "string") return pseudoText(message);
  const out: Record<string, string> = {};
  for (const [field, text] of Object.entries(message)) {
    out[field] = field === "type" ? text : pseudoText(text);
  }
  return out as Message;
}
