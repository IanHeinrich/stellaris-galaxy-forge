import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("zustand", () => import("../../../test/zustandSnapshot"));
vi.mock("../../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("../../scrollParents", () => ({ scrollParents: () => [] }));
vi.mock("react", async () => (await import("../../../test/hookHost")).hostedReact("place"));

import { planetPage } from "../../../test/builders";
import { drawnBy, drawnButton, lastDrawn } from "../../../test/drawn";
import { hookHost } from "../../../test/hookHost";
import { useModifierPickerStore } from "../../../store/bodies/modifierPickerStore";
import { ready } from "../../../lib/read";
import { pickerTarget } from "./bodies/bodyPageFixture";
import { MODIFIER_PICKER } from "./bodies/modifiers/ModifierPicker";
import { ConfirmLine } from "./ConfirmLine";
import { EntityPicker } from "./picker/EntityPicker";
import { resetStores } from "../../../store/storeFixture";

/** As much of an element as giving the focus back asks of one. */
class Drawn {
  isConnected = true;
  tabIndex = 0;
  parentElement: Drawn | null = null;
  constructor(readonly name: string) {}
  focus = () => void (page.activeElement = this);
  closest = () => null as unknown;
  contains = () => false;
  querySelector = () => null;
  getAttribute = () => null;
}

const page = {
  activeElement: null as unknown,
  body: new Drawn("the page"),
  addEventListener: () => undefined,
  removeEventListener: () => undefined,
};
/** Has `el` stand for the element drawn that passes `test`, where the component keeps it. */
function stand(test: Parameters<typeof lastDrawn>[0], el: Drawn): void {
  const { ref } = lastDrawn(test, el.name) as { ref?: { current: unknown } };
  if (ref != null) ref.current = el;
}
const focused = () => (page.activeElement as Drawn).name;

beforeEach(() => {
  vi.stubGlobal("Element", Drawn);
  vi.stubGlobal("HTMLElement", Drawn);
  vi.stubGlobal("document", page);
  vi.stubGlobal("window", page);
  vi.stubGlobal("ResizeObserver", class {});
  resetStores();
});
afterEach(() => vi.unstubAllGlobals());

describe("the focus once an edit's warnings are answered", () => {
  /** Shows the warnings `pressed` asked for in `block` of the page, and answers them with `answer`. */
  async function answered(pressed: Drawn, block: Drawn, answer: string, meanwhile = () => {}) {
    page.activeElement = pressed;
    const line = new Drawn("the warnings");
    line.parentElement = block;
    const host = hookHost(() => {
      const html = renderToStaticMarkup(
        <ConfirmLine
          warnings={["Terraforming stops"]}
          confirmLabel="Add anyway"
          onConfirm={() => undefined}
          onCancel={() => undefined}
        />,
      );
      stand(({ props }) => props.role === "alert", line);
      return html;
    });
    host.render();
    drawnButton(answer).onClick();
    page.activeElement = page.body;
    meanwhile();
    host.unmount();
    await Promise.resolve();
  }

  it.each(["Add anyway", "Cancel"])("goes back to the button that asked on %s", async (answer) => {
    await answered(new Drawn("Add"), new Drawn("Deposits"), answer);
    expect(focused()).toBe("Add");
  });

  it("goes to the block it stood in where the button has gone with its row", async () => {
    const remove = new Drawn("Remove");
    remove.isConnected = false;
    await answered(remove, new Drawn("Deposits"), "Add anyway");
    expect(focused()).toBe("Deposits");
  });

  it("stays where the player moved it", async () => {
    const other = new Drawn("Size");
    const move = () => void (page.activeElement = other);
    await answered(new Drawn("Add"), new Drawn("Deposits"), "Add anyway", move);
    expect(focused()).toBe("Size");
  });
});

describe("the focus once a picker closes", () => {
  const TARGET = pickerTarget(planetPage({ id: 40, class: "pc_barren", size: 12 }));
  const escape = () => {
    const menu = lastDrawn(({ props }) => "onKeyDown" in props, "the menu");
    const event = { target: new Drawn("the search"), preventDefault: vi.fn() };
    (menu.onKeyDown as (e: unknown) => void)({ ...event, key: "Escape", stopPropagation: vi.fn() });
  };

  it.each([
    ["to its button on Escape", escape, "Add modifier"],
    ["to its button on Done", () => drawnButton("Done").onClick(), "Add modifier"],
    ["nowhere on a press outside it", () => useModifierPickerStore.getState().close(), "the page"],
  ])("goes %s", (_, close, to) => {
    useModifierPickerStore.setState({ target: TARGET, choices: ready([]) });
    const opener = new Drawn("Add modifier");
    const host = hookHost(() =>
      drawnBy(() => {
        const html = renderToStaticMarkup(<EntityPicker kind={MODIFIER_PICKER} target={TARGET} />);
        if (!html.includes("dp-open")) return html;
        stand(({ props }) => String(props.className).includes("dp-open"), opener);
        return html;
      }),
    );
    expect(host.render()).toContain("Done");
    close();
    page.activeElement = page.body;
    expect(host.render()).toContain("+ Add modifier");
    expect(focused()).toBe(to);
  });
});
