import type { InputHTMLAttributes } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("react", async () => ({
  ...(await (await import("../../../test/hookHost")).hostedReact()),
  useId: () => "note",
}));

import { drawnBy, lastDrawn } from "../../../test/drawn";
import { hookHost } from "../../../test/hookHost";
import { isSpawnWeight } from "../../../lib/scenario/spawn";
import { NumberField } from "./NumberField";
import type { NumberRange } from "./typedInto";

const onApply = vi.fn<(n: number) => void>();
let page: EventTarget;
beforeEach(() => {
  onApply.mockClear();
  page = new EventTarget();
  vi.stubGlobal("document", page);
});
afterEach(() => vi.unstubAllGlobals());

/** Whether `type` on what `matches` a selector goes on to it; `detail` counts the clicks. */
function reaches(
  type: "pointerdown" | "mousedown" | "click" | "dblclick",
  matches = "",
  detail = 1,
): boolean {
  const event = new Event(type, { cancelable: true });
  const closest = (selector: string) => (selector.split(", ").includes(matches) ? {} : null);
  Object.defineProperties(event, { target: { value: { closest } }, detail: { value: detail } });
  return page.dispatchEvent(event);
}

/** Presses what `matches` a selector: the `nth` press of a run, as the browser counts them. */
function pressOn(matches = "", nth = 1): void {
  expect(reaches("pointerdown", matches, 0)).toBe(true);
  expect(reaches("mousedown", matches, nth)).toBe(true);
}

/** The field on `value`, with what the player does to it; `inWindow` puts it in one. */
function fieldOn(value: number, range?: NumberRange, inWindow = false) {
  const props = { value };
  let blurs = 0;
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
        currentTarget: {
          value: String(text),
          closest: () => (inWindow ? {} : null),
          blur: () => {
            blurs += 1;
            onBlur();
          },
        },
      });
      return stop.mock.calls.length === 0;
    },
    blurs: () => blurs,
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

    const refusal = "system.spawn.weight_refused";
    const ruled = fieldOn(1, { min: 0, rule: { takes: isSpawnWeight, refusal } });
    ruled.type("0");
    ruled.blur();
    expect(ruled.note()).toBe("A spawn weight must be more than zero.");
    expect(onApply).not.toHaveBeenCalled();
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

  it("keeps the focus on Enter in a window, whose keys work only from inside it", () => {
    const field = fieldOn(1, { min: 0 }, true);
    field.type("5");
    field.press("Enter");
    expect(onApply.mock.calls).toEqual([[5]]);
    expect(field.blurs()).toBe(0);

    const onMap = fieldOn(1, { min: 0 });
    onMap.type("5");
    onMap.press("Enter");
    expect(onMap.blurs()).toBe(1);
  });

  it("settles what is typed before a press anywhere else does anything", () => {
    const field = fieldOn(1, { min: 0 });
    field.type("5");
    expect(field.shows()).toBe("5");
    expect(reaches("pointerdown", "", 0)).toBe(true);
    expect(onApply.mock.calls).toEqual([[5]]);
    reaches("mousedown");
    expect(reaches("click", "button.primary")).toBe(true);
    expect(reaches("dblclick", "", 2)).toBe(true);
  });

  it("stops the action a press is for when it can't take the number, and only that press", () => {
    const field = fieldOn(400, { min: 1, max: 460 });
    const press = (matches: string) => {
      pressOn(matches);
      return reaches("click", matches);
    };
    for (const action of ["button.primary", 'button[type="submit"]']) {
      field.type("900");
      expect(field.shows()).toBe("900");
      expect(press(action)).toBe(false);
      expect(field.note()).toBe("Enter 1 to 460");
      expect(field.shows()).toBe("400");
      expect(press(action)).toBe(true);
    }

    field.type("900");
    field.shows();
    expect(press("button.cancel")).toBe(true);

    field.type("900");
    field.shows();
    press("");
    pressOn("", 2);
    expect(reaches("dblclick", "", 2)).toBe(false);
    expect(reaches("click", "button.primary", 0)).toBe(true);
    expect(onApply).not.toHaveBeenCalled();
  });

  it("lets a press on the map draw with the last number it took, and shows why", () => {
    const size = fieldOn(40, { min: 5, max: 400 });
    let drawnAt = "";
    size.type("9999");
    expect(size.shows()).toBe("9999");
    page.addEventListener("pointerdown", () => (drawnAt = size.shows()));
    pressOn("canvas");
    expect(drawnAt).toBe("40");
    expect(size.note()).toBe("Enter 5 to 400");
    expect(onApply).not.toHaveBeenCalled();
  });
});
