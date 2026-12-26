import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it, vi } from "vitest";
import { lastDrawn } from "../../../test/drawn";
import { RadioButtons } from "./RadioButtons";

const CHOICES = [
  { value: "a", label: "A" },
  { value: "b", label: "B" },
  { value: "c", label: "C" },
] as const;

/** The row with `value` chosen, and what a key pressed in it picks and moves the focus to. */
function rowOn(value: "a" | "b" | "c" | null) {
  const onPick = vi.fn<(v: string) => void>();
  const html = renderToStaticMarkup(
    <RadioButtons label="Letter" choices={CHOICES} value={value} onPick={onPick} />,
  );
  const row = lastDrawn(({ props }) => props.role === "radiogroup", "the row") as unknown as {
    onKeyDown(e: unknown): void;
  };
  const press = (key: string, held: object = {}) => {
    onPick.mockClear();
    const focused: number[] = [];
    const buttons = CHOICES.map((_, i) => ({ focus: () => focused.push(i) }));
    const currentTarget = { querySelectorAll: () => buttons };
    row.onKeyDown({ key, preventDefault: () => {}, currentTarget, ...held });
    return { picked: onPick.mock.calls.flat(), focused };
  };
  return { html, press };
}

describe("a row of choices", () => {
  it("is one stop for Tab, on the chosen button, or the first with none chosen", () => {
    const stops = (html: string) => [...html.matchAll(/tabindex="(-?\d)"/g)].map((m) => m[1]);
    expect(stops(rowOn("b").html)).toEqual(["-1", "0", "-1"]);
    expect(stops(rowOn(null).html)).toEqual(["0", "-1", "-1"]);
  });

  it("moves the choice and the focus with the arrows, wrapping, and with Home and End", () => {
    const { press } = rowOn("c");
    expect(press("ArrowRight")).toEqual({ picked: ["a"], focused: [0] });
    expect(press("ArrowDown")).toEqual({ picked: ["a"], focused: [0] });
    expect(press("ArrowLeft")).toEqual({ picked: ["b"], focused: [1] });
    expect(press("ArrowUp")).toEqual({ picked: ["b"], focused: [1] });
    expect(press("Home")).toEqual({ picked: ["a"], focused: [0] });
    expect(press("End")).toEqual({ picked: ["c"], focused: [2] });
    expect(rowOn(null).press("ArrowLeft")).toEqual({ picked: ["c"], focused: [2] });
  });

  it("leaves other keys and shortcuts alone", () => {
    const { press } = rowOn("a");
    expect(press("m")).toEqual({ picked: [], focused: [] });
    expect(press("ArrowRight", { ctrlKey: true })).toEqual({ picked: [], focused: [] });
  });
});
