import { describe, expect, it } from "vitest";
import cases from "./formatCases.json";
import { formatMessage, type Message, type MessageArgs } from "./format";

const messages = cases.messages as Record<string, Message>;

describe("the message format", () => {
  it.each(
    [...cases.cases, ...cases.ordinalCases].map((c) => [`${c.key} in ${c.locale}`, c] as const),
  )("%s", (_, c) => {
    const args = (c as { args?: MessageArgs }).args;
    expect(formatMessage((key) => messages[key], c.key, args, c.locale)).toBe(c.expected);
  });
});
