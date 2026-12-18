import { Fragment, type ReactNode } from "react";
import { t, type MessageArgs, type MessageKey } from "../lib/i18n";

/** Brackets a node's index while the message is formatted; no message or argument holds it. */
const MARK = "\u0000";
const MARKED = new RegExp(`${MARK}(\\d+)${MARK}`);

/**
 * The message `key` with each `{name}` that `nodes` names filled by its node, so a sentence with a
 * link, a button or a field in it stays one message. `args` fill the rest as `t` does. Called
 * while a component draws, so a component that reads `useT` draws it again in a new language.
 */
export function richMessage(
  key: MessageKey,
  nodes: Readonly<Record<string, ReactNode>>,
  args: MessageArgs = {},
): ReactNode {
  const names = Object.keys(nodes);
  const marks = Object.fromEntries(names.map((name, i) => [name, `${MARK}${i}${MARK}`]));
  const pieces = t(key, { ...args, ...marks }).split(MARKED);
  return (
    <>
      {pieces.map((piece, i) =>
        i % 2 === 0 ? piece : <Fragment key={i}>{nodes[names[Number(piece)]]}</Fragment>,
      )}
    </>
  );
}
