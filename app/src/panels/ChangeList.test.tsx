import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { detail } from "../test/builders";
import { shown } from "../test/elements";
import { ChangeList } from "./ChangeList";

describe("the change list", () => {
  it("numbers each change, and is a button only where a click does something", () => {
    const moved = { seq: 1, description: detail("Moved Sol") };
    const plain = renderToStaticMarkup(<ChangeList changes={[moved]} />);
    expect(shown(plain)).toBe("#1 Moved Sol");
    expect(plain).not.toContain('role="button"');

    const undone = { ...moved, mark: "undone" as const, onPick: () => undefined };
    const clickable = renderToStaticMarkup(<ChangeList changes={[undone]} />);
    expect(clickable).toContain('role="button"');
    expect(clickable).toContain('class="undone"');
  });
});
