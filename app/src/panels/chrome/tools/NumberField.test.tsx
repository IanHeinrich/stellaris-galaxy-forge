import type { InputHTMLAttributes } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("react", async () => ({
  ...(await (await import("../../../test/hookHost")).hostedReact()),
  useId: () => "note",
}));

import { drawnBy, lastDrawn } from "../../../test/drawn";
import { hookHost } from "../../../test/hookHost";
import { NumberField } from "./NumberField";
import type { NumberRange } from "./typedInto";

const onApply = vi.fn<(n: number) => void>();
beforeEach(() => onApply.mockClear());

/** The field on `value`, with what the player does to it; `inForm` puts it in one. */
function fieldOn(value: number, range?: NumberRange, inForm = false) {
  const props = { value };
  const host = hookHost(() =>
    NumberField({ label: "Radius", value: props.value, range, step: 0.1, onApply }),
  );
  const html = () => drawnBy(() => renderToStaticMarkup(host.render()));
  const input = () => {
    html();
    return lastDrawn(({ type }) => type === "input", "the input") as unknown as Record<
      "onChange" | "onBlur" | "onKeyDown",
      (e?: unknown) => void
    > &
      InputHTMLAttributes<HTMLInputElement>;
  };
  return {
    shows: () => String(input().value),
    note: () => /<span id="note"[^>]*>([^<]*)</.exec(html())?.[1] ?? null,
    type: (text: string) => input().onChange({ target: { value: text } }),
    blur: () => input().onBlur(),
    /** Whether the press went on to the form or list around the field. */
    press(key: string): boolean {
      const { value: text, onKeyDown, onBlur } = input();
      const stop = vi.fn();
      onKeyDown({
        key,
        preventDefault: stop,
        stopPropagation: stop,
        currentTarget: { value: String(text), form: inForm ? {} : null, blur: () => onBlur() },
      });
      return stop.mock.calls.length === 0;
    },
    set: (next: number) => (props.value = next),
  };
}

describe("a number field", () => {
  it("can be emptied while typing, and keeps its value until it is given another", () => {
    const field = fieldOn(300, { min: 10, max: 460 });
    field.type("");
    expect(field.shows()).toBe("");
    expect(field.note()).toBeNull();
    field.blur();
    expect(field.shows()).toBe("300");
    expect(onApply).not.toHaveBeenCalled();

    field.type("");
    field.type("120.5");
    field.blur();
    expect(onApply.mock.calls).toEqual([[120.5]]);
  });

  it("keeps its value and says what range it takes when it is given a number outside it", () => {
    const field = fieldOn(300, { min: 10, max: 460 });
    for (const [text, leave] of [
      ["461", () => field.blur()],
      ["9", () => field.press("Enter")],
    ] as const) {
      field.type(text);
      expect(field.note()).toBeNull();
      leave();
      expect(field.shows()).toBe("300");
      expect(field.note()).toBe("Enter 10 to 460");
    }
    expect(onApply).not.toHaveBeenCalled();

    field.type("4");
    expect(field.note()).toBeNull();
    field.press("Escape");
    expect(field.note()).toBeNull();

    const open = fieldOn(1, { min: 0 });
    open.type("-1");
    open.blur();
    expect(open.note()).toBe("Enter 0 or more");
  });

  it("takes the note away once its value changes some other way", () => {
    const field = fieldOn(300, { min: 10, max: 460 });
    field.type("900");
    field.blur();
    field.set(310);
    expect(field.note()).toBeNull();
  });

  it("applies on Enter before its form is submitted, and holds the form back for a number it can't take", () => {
    const field = fieldOn(300, { min: 10, max: 460 }, true);
    field.type("900");
    expect(field.press("Enter")).toBe(false);
    expect(onApply).not.toHaveBeenCalled();

    field.type("320");
    expect(field.press("Enter")).toBe(true);
    expect(onApply.mock.calls).toEqual([[320]]);
  });
});
