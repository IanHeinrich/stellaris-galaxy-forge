import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, expect, it, vi } from "vitest";

vi.mock("react", async () => (await import("../test/hookHost")).hostedReact("place"));

import { lastDrawn } from "../test/drawn";
import { hookHost } from "../test/hookHost";
import { commitTyped } from "../store/editor/editQueue";
import { ComboField } from "./ComboField";

afterEach(() => vi.unstubAllGlobals());

const FIELD = (
  <ComboField
    label="Owner"
    value="Terran Federation"
    items={[
      { key: "1", label: "Tzynn Empire" },
      { key: "2", label: "Blorg Commonality" },
    ]}
    more="More"
    empty="None"
    onPick={() => undefined}
  />
);

interface Input {
  onFocus(e: object): void;
  onChange(e: object): void;
  onBlur(): void;
}

it("keeps its value in sight while its list is open, until something is typed", () => {
  const { render } = hookHost(() => renderToStaticMarkup(FIELD));
  const input = () => lastDrawn(({ type }) => type === "input", "the input") as unknown as Input;
  /** What the field reads, and the rows of its list. */
  const seen = () => {
    const html = render();
    const [, typed] = /<input[^>]* value="([^"]*)"/.exec(html)!;
    const placeholder = /<input[^>]* placeholder="([^"]*)"/.exec(html)?.[1] ?? "";
    const rows = [...html.matchAll(/class="combo-label">([^<]*)/g)].map((m) => m[1]);
    return { reads: typed || placeholder, rows };
  };
  expect(seen()).toEqual({ reads: "Terran Federation", rows: [] });

  input().onFocus({ currentTarget: {} });
  const every = ["Tzynn Empire", "Blorg Commonality"];
  expect(seen()).toEqual({ reads: "Terran Federation", rows: every });

  input().onChange({ target: { value: "blo" } });
  expect(seen()).toEqual({ reads: "blo", rows: ["Blorg Commonality"] });

  input().onBlur();
  expect(seen()).toEqual({ reads: "Terran Federation", rows: [] });
});

it("drops what is typed and keeps its list closed as a save asks for the field's edit", () => {
  const { render } = hookHost(() => renderToStaticMarkup(FIELD));
  const input = () => lastDrawn(({ type }) => type === "input", "the input") as unknown as Input;
  class Field {
    tagName = "INPUT";
    type = "text";
    isConnected = true;
    select = vi.fn();
    closest = () => null;
    blur = () => input().onBlur();
    focus = () => input().onFocus({ currentTarget: this });
  }
  const field = new Field();
  vi.stubGlobal("HTMLElement", Field);
  vi.stubGlobal("document", { activeElement: field });
  render();
  field.focus();
  input().onChange({ target: { value: "blo" } });
  expect(render()).toContain('aria-expanded="true"');

  commitTyped();
  expect(render()).toContain('aria-expanded="false"');
  expect(field.select).toHaveBeenCalled();
});
