import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("react", async () => (await import("../../../test/hookHost")).hostedReact("place"));
vi.mock("react-dom", () => ({ createPortal: (children: unknown) => children }));
vi.mock("zustand", () => import("../../../test/zustandSnapshot"));
vi.mock("../../useTextureUrl", () => ({
  useTextureUrl: ([key]: readonly string[]) => key && `tex:${key}`,
  useTextureFailed: () => false,
}));

import type { PlanetPage } from "../../../generated/PlanetPage";
import { failed, ready } from "../../../lib/read";
import { bindStores } from "../../../store/bindStores";
import { editResult, planetClassView, planetPage } from "../../../store/fixture";
import { useGameDataStore } from "../../../store/gameDataStore";
import { drawnBy, drawnButton, drawnCheckbox, lastDrawn } from "../../../test/drawn";
import { hookHost } from "../../../test/hookHost";
import { mockedIpc } from "../../../test/ipc";
import { details, land, open, planet, resetStores } from "../../inspector/inspectorFixture";
import { landPage, render, WORLD } from "../../inspector/entity/bodies/bodyPageFixture";
import { planetPicture } from "./look";

bindStores();

const MODELS = [
  { entity: "arctic_02_entity", label: "Arctic 2", classes: ["pc_arctic"] },
  { entity: "wreck_entity", label: "Wreck", classes: [] },
];
const LANDSCAPES = [
  { landscape: "pc_arctic", label: "Arctic World", classes: ["pc_arctic"] },
  { landscape: "pc_junkheap", label: "Junkheap", classes: [] },
];
const MOON = 745;

beforeEach(async () => {
  vi.useFakeTimers();
  vi.clearAllMocks();
  resetStores();
  vi.stubGlobal("document", {
    querySelector: () => ({}),
    getElementById: () => null,
    addEventListener: () => undefined,
    removeEventListener: () => undefined,
  });
  await open("save");
  useGameDataStore.setState({
    planetModels: ready(MODELS),
    planetLandscapes: ready(LANDSCAPES),
    planetClasses: new Map([["pc_arctic", planetClassView("pc_arctic", false)]]),
    names: new Map([["pc_arctic", "Arctic World"]]),
  });
  mockedIpc.applyOp.mockResolvedValue(editResult());
});

afterEach(() => {
  vi.unstubAllGlobals();
  vi.useRealTimers();
});

/** The page of body `id`, drawn again with what was pressed since. */
function pageOf(id = WORLD): () => string {
  const host = hookHost(() => drawnBy(() => render(id)));
  return () => host.render();
}

/** The arctic world's page with `over`, and its look window opened from it. */
async function openedLook(over: Partial<PlanetPage> = {}): Promise<() => string> {
  await landPage(planetPage({ id: WORLD, class: "pc_arctic", ...over }));
  const draw = pageOf();
  draw();
  drawnButton("Edit look").onClick();
  draw();
  return draw;
}

const list = (label: string) =>
  lastDrawn(
    ({ props }) => props.role === "listbox" && props["aria-label"] === label,
    `the ${label} list`,
  ) as { onKeyDown(e: object): void };
const choose = (label: string) =>
  (
    lastDrawn(({ type, props }) => type === "li" && props.title === label, label) as {
      onClick(): void;
    }
  ).onClick();
const ring = (checked: boolean) =>
  (drawnCheckbox().onChange as (e: object) => void)({ currentTarget: { checked } });
async function submit(): Promise<void> {
  const { onSubmit } = lastDrawn(({ type }) => type === "form", "the window's form");
  (onSubmit as (e: object) => void)({ preventDefault: () => undefined });
  await vi.advanceTimersByTimeAsync(0);
}

const lookLine = (html: string) => /<span class="look-set">(.*?)<\/span>/.exec(html)?.[1];
const pictures = (html: string) =>
  [...html.matchAll(/class="(look-(?:planet|landscape)[^"]*)"><img src="tex:([^"]*)"/g)].map(
    ([, className, key]) => [className, key],
  );
const tiles = (html: string) =>
  [...html.matchAll(/<li [^>]*title="([^"]*)"/g)].map(([, label]) => label);

describe("a planet page's Look row", () => {
  it("says what the planet has in place of its class's own look", async () => {
    await landPage(planetPage({ id: WORLD, class: "pc_arctic" }));
    expect(lookLine(pageOf()())).toBe("Class default");

    resetStores();
    await open("save");
    useGameDataStore.setState({
      planetModels: ready(MODELS),
      planetLandscapes: ready(LANDSCAPES),
    });
    await land(
      details({
        planets: [
          planet(WORLD, "Nekkar_I", {
            class: "pc_arctic",
            ring: true,
            entity_name: "wreck_entity",
          }),
        ],
      }),
    );
    await landPage(planetPage({ id: WORLD, class: "pc_arctic", landscape: "pc_from_a_mod" }));
    expect(lookLine(pageOf()())).toBe("Wreck model, pc_from_a_mod landscape, Ring");
  });
});

describe("the look window", () => {
  it("shows every choice, and says only the look changes", async () => {
    const draw = await openedLook();
    const html = draw();
    expect(html).toMatch(/role="dialog" aria-modal="true" aria-label="Look of [^"]+"/);
    expect(html).toContain(
      "This only changes how it looks. Its class stays Arctic World, with the same habitability and districts.",
    );
    expect(tiles(html)).toEqual([
      "Default",
      "Arctic 2",
      "Wreck",
      "Arctic World (class default)",
      "Arctic World",
      "Junkheap",
    ]);
    expect(html).toContain('<div class="look-group muted">Usual for Arctic World</div>');
    expect(html).toContain('<div class="look-group muted">Other models</div>');
    expect(html).toContain("<h2>Model · Default</h2>");
    expect(html).toContain("<h2>Landscape · Arctic World (class default)</h2>");
    expect(pictures(html)).toEqual([
      ["look-planet framed", "planet_disc:pc_arctic:haze:pc_arctic:px512"],
      ["look-landscape", "landscape:pc_arctic:px800"],
    ]);
    expect(drawnButton("Save changes").disabled).toBe(true);
    await submit();
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
  });

  it("pictures what is chosen, and saves it as one edit", async () => {
    const draw = await openedLook();
    choose("Wreck");
    draw();
    choose("Junkheap");
    draw();
    ring(true);
    const html = draw();
    expect(html).toContain("<h2>Model · Wreck</h2>");
    expect(pictures(html)).toEqual([
      ["look-planet framed", "planet_model:wreck_entity:ring:haze:pc_arctic:px512"],
      ["look-landscape", "landscape:pc_junkheap:px800"],
    ]);
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();

    await submit();
    expect(mockedIpc.applyOp.mock.calls).toEqual([
      [
        {
          type: "Batch",
          description: { key: "ops.changed_look", args: { body: expect.any(String) } },
          ops: [
            { type: "SetBodyModel", body: WORLD, entity: "wreck_entity" },
            { type: "SetBodyLandscape", body: WORLD, landscape: "pc_junkheap" },
            { type: "SetBodyRing", body: WORLD, ring: true },
          ],
        },
      ],
    ]);
    expect(draw()).not.toContain('role="dialog"');
  });

  it.each([
    [
      "Arctic World (class default)",
      { landscape: "pc_junkheap" },
      { type: "SetBodyLandscape", body: WORLD, landscape: null },
    ],
    [
      "Default",
      { entity_name: "wreck_entity" },
      { type: "SetBodyModel", body: WORLD, entity: null },
    ],
  ])("sends one change alone: %s takes the planet's own off", async (label, over, op) => {
    const draw = await openedLook(over);
    choose(label);
    draw();
    await submit();
    expect(mockedIpc.applyOp.mock.calls).toEqual([[op]]);
  });

  it("keeps the choices where the edit is refused, and closes on Cancel", async () => {
    const draw = await openedLook();
    choose("Wreck");
    draw();
    mockedIpc.applyOp.mockRejectedValue(new Error("refused"));
    await submit();
    expect(draw()).toContain("<h2>Model · Wreck</h2>");

    drawnButton("Cancel").onClick();
    expect(draw()).not.toContain('role="dialog"');
    expect(mockedIpc.applyOp).toHaveBeenCalledTimes(1);
  });

  it("chooses with the arrow keys and saves with Enter", async () => {
    const draw = await openedLook();
    const requestSubmit = vi.fn();
    const key = (name: string) => ({
      key: name,
      repeat: false,
      currentTarget: { closest: () => ({ requestSubmit }) },
      preventDefault: () => undefined,
      stopPropagation: () => undefined,
    });
    list("Model").onKeyDown(key("ArrowRight"));
    expect(draw()).toContain("<h2>Model · Arctic 2</h2>");
    list("Model").onKeyDown(key("End"));
    expect(draw()).toContain("<h2>Model · Wreck</h2>");
    list("Model").onKeyDown(key("Enter"));
    expect(requestSubmit).toHaveBeenCalledTimes(1);
  });

  it("searches each list by itself", async () => {
    const draw = await openedLook();
    const search = lastDrawn(
      ({ type, props }) => type === "input" && props["aria-label"] === "Search landscapes",
      "the landscapes' search",
    ) as { onChange(e: object): void };
    search.onChange({ target: { value: "JUNK" } });
    expect(tiles(draw())).toEqual(["Default", "Arctic 2", "Wreck", "Junkheap"]);
    search.onChange({ target: { value: "zzz" } });
    const html = draw();
    expect(tiles(html)).toEqual(["Default", "Arctic 2", "Wreck"]);
    expect(html).toContain("Nothing matches that search.");
  });

  it("keeps a landscape the install lacks on offer after another is chosen", async () => {
    const draw = await openedLook({ landscape: "pc_from_a_mod" });
    choose("Junkheap");
    expect(tiles(draw())).toContain("pc_from_a_mod");
  });

  it("says why a list couldn't be read, and still shows the class's own", async () => {
    const draw = await openedLook();
    useGameDataStore.setState({ planetModels: failed("no models") });
    const html = draw();
    expect(html).toContain("Couldn&#x27;t read this list: no models ");
    expect(tiles(html).slice(0, 2)).toEqual(["Default", "Arctic World (class default)"]);
  });

  it.each([
    [false, []],
    [true, ["Ring"]],
  ])("offers a moon with ring %s the boxes %j", async (ringed, boxes) => {
    await land(
      details({
        planets: [
          planet(WORLD, "Nekkar_I"),
          planet(MOON, "Nekkar_I_a", { moon: true, parent: WORLD, ring: ringed }),
        ],
      }),
    );
    await landPage(planetPage({ id: MOON, parent: WORLD }));
    const draw = pageOf(MOON);
    draw();
    drawnButton("Edit look").onClick();
    const window = draw().split('class="look-under"')[1];
    expect([...window.matchAll(/type="checkbox"[^>]*\/>([^<]*)</g)].map((m) => m[1])).toEqual(
      boxes,
    );
  });
});

describe("a planet's large picture", () => {
  const LOOK = { model: null, landscape: null, ring: true };
  const view = planetClassView("pc_x", false);

  it("breaks a shattered world as its id does, and shows a flat one's icon", () => {
    expect(planetPicture("pc_x", { ...view, shattered: true }, 7, LOOK)).toEqual({
      art: "planet_disc_shattered:pc_x:7",
      framed: false,
    });
    const habitat = { ...view, flat_art: true, icon_sprite: "GFX_habitat" };
    expect(planetPicture("pc_x", habitat, 7, LOOK)).toEqual({
      art: "sprite:GFX_habitat",
      framed: false,
    });
  });

  it("shows a model chosen for either", () => {
    const chosen = { ...LOOK, model: "wreck_entity" };
    expect(planetPicture("pc_x", { ...view, shattered: true }, 7, chosen)).toEqual({
      art: "planet_model:wreck_entity:ring:haze:pc_x:px512",
      framed: true,
    });
  });
});
