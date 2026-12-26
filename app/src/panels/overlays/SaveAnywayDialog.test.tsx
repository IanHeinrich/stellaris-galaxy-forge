import type { KeyboardEvent } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import { useFileSessionStore, type SaveAnywayPrompt } from "../../store/fileSessionStore";
import { buttonIn, buttons, elements } from "../../test/elements";
import { ENTER, ESCAPE, SPACE } from "../keys";
import { SaveAnywayDialog } from "./SaveAnywayDialog";

const resolve = vi.fn<(ok: boolean) => void>();

function ask(over: Partial<SaveAnywayPrompt> = {}): void {
  const saveAnywayPrompt: SaveAnywayPrompt = {
    title: "status.links_disagree.title",
    question: "status.links_disagree.question",
    args: { findings: "finding a\nfinding b" },
    ok: "status.save_anyway.ok",
    focus: "cancel",
    resolve,
    ...over,
  };
  useFileSessionStore.setState({ saveAnywayPrompt });
}

beforeEach(() => {
  resolve.mockReset();
  useFileSessionStore.setState({ ...useFileSessionStore.getInitialState() });
});

/** The label of the button that takes focus as the dialog opens. */
function focused(html: string): string[] {
  return buttons((html.match(/<button[^>]*autofocus[^>]*>.*?<\/button>/g) ?? []).join(""));
}

/** Presses `key` on the first element under the dialog whose handler takes it, from the inside out. */
function press(key: string, repeat = false): { prevented: boolean } {
  const e = { key, repeat, preventDefault: vi.fn(), stopPropagation: vi.fn() };
  const handlers = elements(<SaveAnywayDialog />)
    .map((el) => (el.props as { onKeyDown?: (e: KeyboardEvent) => void }).onKeyDown)
    .filter((handler) => handler !== undefined)
    .reverse();
  for (const handler of handlers) handler(e as unknown as KeyboardEvent);
  return { prevented: e.preventDefault.mock.calls.length > 0 };
}

describe("the Save anyway dialog", () => {
  it("shows nothing until a save asks", () => {
    expect(renderToStaticMarkup(<SaveAnywayDialog />)).toBe("");
  });

  it("gives what follows the question a paragraph each, with the same arguments", () => {
    ask({
      question: "status.restore.question",
      more: ["status.restore.keeps_current"],
      args: { file: "a.sav", when: "today" },
    });
    const html = renderToStaticMarkup(<SaveAnywayDialog />);
    expect(html.match(/<p[^>]*>[^<]*/g)?.map((p) => p.replace(/<p[^>]*>/, ""))).toEqual([
      "a.sav goes back to the version replaced today.",
      "The file as it is now becomes a backup, so you can restore it again.",
    ]);
  });

  it("shows the question with its findings a line each, and focuses Cancel", () => {
    ask();
    const html = renderToStaticMarkup(<SaveAnywayDialog />);
    expect(html).toContain("Save with links that disagree?</h1>");
    expect(html).toContain("finding a\nfinding b");
    expect(buttons(html)).toEqual(["Cancel", "Save anyway"]);
    expect(focused(html)).toEqual(["Cancel"]);
  });

  it("focuses the other button where the question says so", () => {
    ask({ ok: "status.links_broken.copy", focus: "ok" });
    expect(focused(renderToStaticMarkup(<SaveAnywayDialog />))).toEqual(["Save as a copy"]);
  });

  it.each([
    ["Save anyway", true],
    ["Cancel", false],
  ])("%s answers %s", (label, answer) => {
    ask();
    buttonIn(<SaveAnywayDialog />, label)!.props.onClick();
    expect(resolve).toHaveBeenCalledExactlyOnceWith(answer);
    expect(useFileSessionStore.getState().saveAnywayPrompt).toBeNull();
  });

  it("Escape answers no", () => {
    ask();
    press(ESCAPE);
    expect(resolve).toHaveBeenCalledExactlyOnceWith(false);
  });

  it("a press on the backdrop answers no", () => {
    ask();
    const [scrim] = elements(<SaveAnywayDialog />);
    const target = {};
    (scrim.props as { onPointerDown(e: object): void }).onPointerDown({
      target,
      currentTarget: target,
    });
    expect(resolve).toHaveBeenCalledExactlyOnceWith(false);
  });

  it("a key held since before it opened presses no button, and a new press does", () => {
    ask();
    for (const key of [ENTER, SPACE]) {
      expect(press(key, true).prevented).toBe(true);
      expect(press(key).prevented).toBe(false);
    }
    expect(resolve).not.toHaveBeenCalled();
  });
});
