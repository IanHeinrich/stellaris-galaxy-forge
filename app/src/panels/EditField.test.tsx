import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("react", async () => (await import("../test/hookHost")).hostedReact());
vi.mock("zustand", () => import("../test/zustandSnapshot"));

import type { ChangeEvent, FocusEvent, InputHTMLAttributes, KeyboardEvent } from "react";
import { lastDrawn } from "../test/drawn";
import { hookHost } from "../test/hookHost";
import { TextField } from "./EditField";

const onCommit = vi.fn<(n: number) => void>();

/** A number field on `props.value`, with what the player does to it. */
function fieldOn(value: number, display?: (n: number) => string) {
  const props = { value };
  const host = hookHost(() =>
    TextField({
      kind: "number",
      sends: null,
      label: "Energy",
      value: props.value,
      display: display?.(props.value),
      onCommit,
    }),
  );
  const input = () => {
    host.render();
    return lastDrawn(
      ({ type }) => type === "input",
      "the input",
    ) as InputHTMLAttributes<HTMLInputElement>;
  };
  return {
    shows: () => input().value,
    focus: () => input().onFocus?.({} as FocusEvent<HTMLInputElement>),
    type: (text: string) =>
      input().onChange?.({ target: { value: text } } as ChangeEvent<HTMLInputElement>),
    blur: () => input().onBlur?.({} as FocusEvent<HTMLInputElement>),
    escape: () => {
      const { onKeyDown, onBlur } = input();
      const blur = () => onBlur?.({} as FocusEvent<HTMLInputElement>);
      onKeyDown?.({
        key: "Escape",
        currentTarget: { blur },
      } as unknown as KeyboardEvent<HTMLInputElement>);
    },
    /** A fresh read lands with another value. */
    reads: (next: number) => (props.value = next),
  };
}

beforeEach(() => onCommit.mockClear());

describe.each([
  ["with a display of its own", (n: number) => n.toFixed(1)],
  ["without one", undefined],
])("a number field %s", (_, display) => {
  it("commits what is typed, and nothing for a visit, the same text or Escape", () => {
    const field = fieldOn(100.25, display);
    field.focus();
    expect(field.shows()).toBe("100.25");
    field.blur();
    field.focus();
    field.type("100.2");
    field.type("100.25");
    field.blur();
    field.focus();
    field.type("7");
    field.escape();
    expect(onCommit).not.toHaveBeenCalled();
    field.focus();
    field.type("-7");
    field.blur();
    expect(onCommit.mock.calls).toEqual([[-7]]);
  });

  it("writes nothing back when another value lands while it is only focused", () => {
    const field = fieldOn(100, display);
    field.focus();
    field.reads(5);
    field.blur();
    expect(onCommit).not.toHaveBeenCalled();
    expect(field.shows()).toBe(display === undefined ? "5" : display(5));
  });

  it("commits what is typed when another value lands meanwhile", () => {
    const field = fieldOn(100, display);
    field.focus();
    field.type("7");
    field.reads(5);
    field.blur();
    expect(onCommit.mock.calls).toEqual([[7]]);
  });
});
