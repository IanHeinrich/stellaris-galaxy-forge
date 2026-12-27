import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("zustand", () => import("../../../test/zustandSnapshot"));
vi.mock("../../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("../../scrollParents", () => ({ scrollParents: () => [] }));
vi.mock("react", async () => (await import("../../../test/hookHost")).hostedReact("place"));

import { planetPage } from "../../../test/builders";
import { drawnBy, drawnButton, lastDrawn } from "../../../test/drawn";
import { hookHost } from "../../../test/hookHost";
import { useResourcePickerStore } from "../../../store/empires/resourcePickerStore";
import { ready } from "../../../lib/read";
import { landPage, render, WORLD } from "./bodies/bodyPageFixture";
import { RESOURCE_PICKER } from "./empires/ResourcePicker";
import { ConfirmLine } from "./ConfirmLine";
import { SpreadActions } from "./RowParts";
import { EntityPicker } from "./picker/EntityPicker";
import { bindStores } from "../../../store/bindStores";
import { editResult } from "../../../store/fixture";
import { mockedIpc } from "../../../test/ipc";
import type { PlanetPage } from "../../../generated/PlanetPage";
import { open as openSystem, resetStores } from "../inspectorFixture";

bindStores();

/** As much of an element as giving the focus back asks of one. */
class Drawn {
  isConnected = true;
  tabIndex = 0;
  parentElement: Drawn | null = null;
  previousElementSibling = null;
  firstElementChild = null;
  /** Without a `box` of its own, as `display: contents` leaves it, it takes no focus. */
  constructor(
    readonly name: string,
    readonly box = true,
  ) {}
  focus = () => {
    if (this.box) page.activeElement = this;
  };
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

  it("goes past a block with no box of its own", async () => {
    const remove = new Drawn("Remove");
    remove.isConnected = false;
    const block = new Drawn("the class's rows", false);
    block.parentElement = new Drawn("the body's rows");
    await answered(remove, block, "Add anyway");
    expect(focused()).toBe("the body's rows");
  });

  it("stays where the player moved it", async () => {
    const other = new Drawn("Size");
    const move = () => void (page.activeElement = other);
    await answered(new Drawn("Add"), new Drawn("Deposits"), "Add anyway", move);
    expect(focused()).toBe("Size");
  });
});

describe("the focus once a removed deposit's row goes", () => {
  const JUNGLE = { id: 3, kind: "d_dense_jungle", swap_type: null };
  const ROCKS = { id: 4, kind: "d_minerals_3", swap_type: null };
  const world = (extra: Partial<PlanetPage>) => planetPage({ id: WORLD, ...extra });
  const clearing: PlanetPage["clearing"] = [{ deposit: JUNGLE.id, cost: [] }];

  beforeEach(async () => {
    vi.useFakeTimers();
    await openSystem("save");
    const touched_entities = [{ kind: "planet" as const, id: WORLD }];
    mockedIpc.applyOp.mockResolvedValue(editResult({ touched_entities }));
  });
  afterEach(() => vi.useRealTimers());

  /** Draws the page, with `row` for the deposit's button and `line` for its warnings. */
  function drawn(row: Drawn, line: Drawn) {
    return hookHost(() =>
      drawnBy(() => {
        const html = render(WORLD);
        if (html.includes("Remove d_dense_jungle")) {
          stand(({ props }) => props["aria-label"] === "Remove d_dense_jungle", row);
        }
        if (html.includes("Remove anyway")) stand(({ props }) => props.role === "alert", line);
        return html;
      }),
    );
  }
  /** Has the page lose `el` once it is no longer drawn, and the focus with it. */
  async function takenOff(el: Drawn): Promise<void> {
    el.isConnected = false;
    if (page.activeElement === el) page.activeElement = page.body;
    await vi.advanceTimersByTimeAsync(0);
  }

  it.each([
    ["at once", []],
    ["after its warnings", clearing],
  ])("goes to the nearest block with a box, for one taken off %s", async (_, cleared) => {
    const [rows, remove, line] = ["the body's rows", "✕", "the warnings"].map((n) => new Drawn(n));
    // The rows a class decides stand in a wrapper that has no box.
    const wrapper = new Drawn("the class's rows", false);
    wrapper.parentElement = rows;
    remove.parentElement = line.parentElement = wrapper;
    await landPage(world({ deposits: [JUNGLE, ROCKS], clearing: cleared }));
    let landed: () => void = () => undefined;
    mockedIpc.getPlanetPage.mockImplementation(
      () => new Promise((done) => (landed = () => done(world({ deposits: [ROCKS] })))),
    );
    const host = drawn(remove, line);
    host.render();
    remove.focus();
    drawnButton("Remove d_dense_jungle").onClick();
    const html = host.render();
    expect(html.includes("Remove anyway")).toBe(cleared.length > 0);
    if (cleared.length > 0) {
      page.activeElement = new Drawn("Remove anyway");
      drawnButton("Remove anyway").onClick();
      page.activeElement = page.body;
      expect(host.render()).toContain("Remove d_dense_jungle");
      await takenOff(line);
      expect(focused()).toBe("✕");
    }
    await vi.advanceTimersByTimeAsync(0);
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({ type: "RemoveDeposit", deposit: 3 });

    // Only once the page is read again does the row go.
    expect(host.render()).toContain("Remove d_dense_jungle");
    expect(focused()).toBe("✕");
    landed();
    await vi.advanceTimersByTimeAsync(0);
    expect(host.render()).not.toContain("Remove d_dense_jungle");
    await takenOff(remove);
    expect(focused()).toBe("the body's rows");
  });
});

it("goes to the row from a button for several planets that has done all it can", async () => {
  const [row, add] = [new Drawn("the row"), new Drawn("Add to other 2")];
  add.parentElement = row;
  let lacking = 2;
  const host = hookHost(() => {
    const html = renderToStaticMarkup(
      <SpreadActions
        lacking={lacking}
        holders={5 - lacking}
        addTitle="Add one to each"
        removeTitle="Remove one from each"
        onAdd={() => undefined}
        onRemove={() => undefined}
      />,
    );
    if (lacking > 0) stand(({ props }) => props.title === "Add one to each", add);
    return html;
  });
  host.render();
  add.focus();
  drawnButton("Add one to each").onClick();
  host.render();
  expect(focused()).toBe("Add to other 2");
  lacking = 0;
  host.render();
  add.isConnected = false;
  page.activeElement = page.body;
  await Promise.resolve();
  expect(focused()).toBe("the row");
});

describe("the focus once a picker closes", () => {
  const TARGET = { key: "resources:0", shown: [], choose: () => undefined };
  const escape = () => {
    const menu = lastDrawn(({ props }) => "onKeyDown" in props, "the menu");
    const event = { target: new Drawn("the search"), preventDefault: vi.fn() };
    (menu.onKeyDown as (e: unknown) => void)({ ...event, key: "Escape", stopPropagation: vi.fn() });
  };

  it.each([
    ["to its button on Escape", escape, "Add resource"],
    ["to its button on Done", () => drawnButton("Done").onClick(), "Add resource"],
    ["nowhere on a press outside it", () => useResourcePickerStore.getState().close(), "the page"],
  ])("goes %s", (_, close, to) => {
    useResourcePickerStore.setState({ target: TARGET, choices: ready([]) });
    const opener = new Drawn("Add resource");
    const host = hookHost(() =>
      drawnBy(() => {
        const html = renderToStaticMarkup(<EntityPicker kind={RESOURCE_PICKER} target={TARGET} />);
        if (!html.includes("dp-open")) return html;
        stand(({ props }) => String(props.className).includes("dp-open"), opener);
        return html;
      }),
    );
    expect(host.render()).toContain("Done");
    close();
    page.activeElement = page.body;
    expect(host.render()).toContain("+ Add resource");
    expect(focused()).toBe(to);
  });
});
