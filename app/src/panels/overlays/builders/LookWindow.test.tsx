import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("react", async () => (await import("../../../test/hookHost")).hostedReact("place"));
vi.mock("zustand", () => import("../../../test/zustandSnapshot"));
vi.mock("../../useTextureUrl", () => ({
  useTextureUrl: (keys: readonly string[]) => {
    asked.push(...keys);
    const key = keys.find((each) => !unmade.has(each));
    return key && !baking.has(key) ? `tex:${key}` : undefined;
  },
  useFirstMakeable: (keys: readonly string[]) => keys.findIndex((each) => !unmade.has(each)),
}));
vi.mock("../../../map/still/StillCanvas", () => ({
  StillCanvas: ({ subject }: { subject: PlacedSystem | null }) => {
    stills.push({ subject });
    return null;
  },
}));
const { asked, unmade, baking, stills } = vi.hoisted(() => ({
  stills: [] as { subject: PlacedSystem | null }[],
  asked: [] as string[],
  unmade: new Set<string>(),
  baking: new Set<string>(),
}));

import { renderToStaticMarkup } from "react-dom/server";
import type { PlacedSystem } from "../../../generated/PlacedSystem";
import type { PlanetClassView } from "../../../generated/PlanetClassView";
import type { PlanetPage } from "../../../generated/PlanetPage";
import type { PlanetSummary } from "../../../generated/PlanetSummary";
import { failed, ready } from "../../../lib/read";
import { bindStores } from "../../../store/bindStores";
import { editResult, planetClassView, planetPage } from "../../../store/fixture";
import { useDetailsStore } from "../../../store/detailsStore";
import { useFileSessionStore } from "../../../store/fileSessionStore";
import { useGameDataStore } from "../../../store/gameDataStore";
import { type Entry, useInspectorStore } from "../../../store/inspectorStore";
import { usePageStore } from "../../../store/pages/pageStore";
import { usePlanetLookStore } from "../../../store/pickers/planetLookStore";
import { armStarClasses } from "../../../store/storeFixture";
import { drawnBy, drawnButton, drawnCheckbox, lastDrawn } from "../../../test/drawn";
import { hookHost } from "../../../test/hookHost";
import { mockedIpc } from "../../../test/ipc";
import { details, land, open, planet, resetStores, SYSTEM } from "../../inspector/inspectorFixture";
import { landPage, STAR, WORLD } from "../../inspector/entity/bodies/bodyPageFixture";
import { PlanetView } from "../../inspector/entity/bodies/PlanetView";
import { modelThumb, planetPictures } from "./look";
import { LookWindow } from "./LookWindow";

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
  vi.stubGlobal(
    "ResizeObserver",
    class {
      observe = () => undefined;
      disconnect = () => undefined;
    },
  );
  asked.length = 0;
  stills.length = 0;
  unmade.clear();
  baking.clear();
  vi.stubGlobal("document", {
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

/** The page of body `id` and the window over it, drawn again with what was pressed since. */
function pageOf(id = WORLD): () => string {
  const entry: Entry = { ref: { kind: "body", system: SYSTEM, id }, label: "Nekkar I" };
  useInspectorStore.setState({ stack: [entry], tab: "overview" });
  const both = (
    <>
      <PlanetView entry={entry} />
      <LookWindow />
    </>
  );
  const host = hookHost(() => drawnBy(() => renderToStaticMarkup(both)));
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

/** The page and window once the choice has rested. */
async function rested(draw: () => string): Promise<string> {
  draw();
  await vi.advanceTimersByTimeAsync(100);
  return draw();
}

/** The arctic world read again as an edit made elsewhere left it. */
async function edited(over: Partial<PlanetSummary>, page: Partial<PlanetPage> = {}) {
  useDetailsStore.getState().invalidate([SYSTEM]);
  await land(details({ planets: [planet(WORLD, "Nekkar_I", { class: "pc_arctic", ...over })] }));
  mockedIpc.getPlanetPage.mockResolvedValue(planetPage({ id: WORLD, class: "pc_arctic", ...page }));
  usePageStore.getState().clear();
  usePageStore.getState().request("planet", WORLD);
  await vi.advanceTimersByTimeAsync(0);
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
    const html = await rested(draw);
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

  it("shows an edit made meanwhile, and saves only what was chosen", async () => {
    const draw = await openedLook({ entity_name: "wreck_entity", landscape: "pc_junkheap" });
    ring(true);
    draw();
    await edited({ class: "pc_tundra" }, { class: "pc_tundra" });
    const html = await rested(draw);
    expect(html).toContain("Its class stays Tundra World");
    expect(html).toContain("<h2>Model · Default</h2>");
    expect(pictures(html)).toEqual([
      ["look-planet framed", "planet_disc:pc_tundra:ring:haze:pc_tundra:px512"],
      ["look-landscape", "landscape:pc_tundra:px800"],
    ]);
    await submit();
    expect(mockedIpc.applyOp.mock.calls).toEqual([
      [{ type: "SetBodyRing", body: WORLD, ring: true }],
    ]);
  });

  it("closes once the planet or the document is gone", async () => {
    const draw = await openedLook();
    mockedIpc.getPlanetPage.mockRejectedValue(new Error("no such planet"));
    usePageStore.getState().clear();
    draw();
    await vi.advanceTimersByTimeAsync(1000);
    draw();
    expect(usePlanetLookStore.getState().planet).toBeNull();
    expect(draw()).not.toContain('role="dialog"');

    usePlanetLookStore.getState().open(SYSTEM, WORLD);
    await open("save");
    expect(usePlanetLookStore.getState().planet).toBeNull();
    expect(useFileSessionStore.getState().kind).toBe("save");
  });

  it("keeps the picture before up until that of a rested choice lands, and asks for no other's", async () => {
    const draw = await openedLook();
    const [planetBefore, landscape] = pictures(draw());
    const wreck = "planet_model:wreck_entity:haze:pc_arctic:px512";
    baking.add(wreck).add("landscape:pc_junkheap:px800");
    asked.length = 0;
    choose("Arctic 2");
    expect(pictures(draw())).toEqual([planetBefore, landscape]);
    await vi.advanceTimersByTimeAsync(60);
    choose("Wreck");
    draw();
    await vi.advanceTimersByTimeAsync(60);
    expect(pictures(draw())).toEqual([planetBefore, landscape]);
    expect(asked.filter((key) => key.endsWith(":px512"))).toEqual([]);
    await vi.advanceTimersByTimeAsync(40);
    choose("Junkheap");
    expect(pictures(await rested(draw))).toEqual([planetBefore, landscape]);
    expect(asked).toContain("landscape:pc_junkheap:px800");
    expect([...new Set(asked.filter((key) => key.endsWith(":px512")))]).toEqual([wreck]);

    baking.clear();
    expect(pictures(draw())).toEqual([
      ["look-planet framed", wreck],
      ["look-landscape", "landscape:pc_junkheap:px800"],
    ]);
  });

  it("shows a model with no picture of its own as the system view does, as its class", async () => {
    const asteroid = {
      ...planetClassView("pc_arctic", false),
      asteroid: true,
      icon_sprite: "GFX_asteroid",
      icon_large_sprite: "GFX_asteroid_big",
    };
    useGameDataStore.setState({ planetClasses: new Map([["pc_arctic", asteroid]]) });
    unmade.add("planet_model:asteroid").add("planet_model:asteroid:haze:pc_arctic:px512");
    unmade.add("model:none:asteroid:px128").add("model:none:asteroid:px512");
    const html = (await openedLook({ entity_name: "asteroid" }))();
    expect(/<li [^>]*title="Asteroid".*?<\/li>/.exec(html)?.[0]).toContain(
      'src="tex:sprite:GFX_asteroid_big"',
    );
    expect(pictures(html)[0]).toEqual(["look-planet", "sprite:GFX_asteroid_big"]);
    expect(html).not.toContain("No picture of this one");
  });

  it("says where neither a model nor the class has a picture, in place of the one before", async () => {
    unmade.add("planet_model:wreck_entity").add("planet_model:wreck_entity:haze:pc_arctic:px512");
    unmade.add("model:none:wreck_entity:px128").add("model:none:wreck_entity:px512");
    const draw = await openedLook();
    expect(pictures(draw())[0][1]).toBe("planet_disc:pc_arctic:haze:pc_arctic:px512");
    unmade.add("planet_disc:pc_arctic").add("planet_disc:pc_arctic:haze:pc_arctic:px512");
    expect(/<li [^>]*title="Wreck".*?<\/li>/.exec(draw())?.[0]).toContain("No picture of this one");
    choose("Wreck");
    const html = draw();
    expect(html).toContain('<div class="look-planet none">');
    expect(pictures(html).map(([className]) => className)).toEqual(["look-landscape"]);

    // The one shown before it doesn't come back under the next.
    baking.add("planet_model:arctic_02_entity:haze:pc_arctic:px512");
    choose("Arctic 2");
    expect(pictures(await rested(draw)).map(([className]) => className)).toEqual([
      "look-landscape",
    ]);
    expect(draw()).not.toContain('<div class="look-planet none">');
  });

  it("names a habitat's own model in words", async () => {
    const draw = await openedLook({ entity_name: "humanoid_01_habitat_phase_03_entity" });
    const html = draw();
    expect(html).toContain("<h2>Model · Humanoid 1 Habitat Phase 3</h2>");
    expect(tiles(html)).toContain("Humanoid 1 Habitat Phase 3");
    expect(lookLine(html)).toBe("Humanoid 1 Habitat Phase 3 model");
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

describe("a star's look window", () => {
  const STAR_MODELS = [
    { entity: "hole_entity", label: "Black Hole", classes: ["pc_black_hole"], star: true },
    { entity: "crisis_star_entity", label: "Crisis Star", classes: [], star: true },
    { entity: "ringing_entity", label: "Ringing", classes: ["pc_ringing_star"], star: true },
  ];
  const starView = (key: string, over: Partial<PlanetClassView> = {}) => ({
    ...planetClassView(key, false),
    star: true,
    icon_large_sprite: `GFX_${key}`,
    ...over,
  });

  /** The look window of a star of class `planetClass`, opened from its page. */
  async function openedStar(
    planetClass: string,
    over: Partial<PlanetPage> = {},
  ): Promise<() => string> {
    armStarClasses({
      sc_a: ["pc_a_star"],
      sc_black_hole: ["pc_black_hole"],
      sc_ringing: ["pc_ringing_star"],
    });
    useGameDataStore.setState({
      planetModels: ready([...MODELS, ...STAR_MODELS]),
      planetClasses: new Map([
        ["pc_a_star", starView("pc_a_star")],
        ["pc_t_star", starView("pc_t_star", { draws_as_planet: true })],
        ["pc_black_hole", starView("pc_black_hole", { star_model: "hole_entity" })],
        ["pc_ringing_star", starView("pc_ringing_star", { star_model: "ringing_entity" })],
      ]),
      names: new Map([
        ["pc_a_star", "Class A Star"],
        ["pc_t_star", "Brown Dwarf"],
        ["pc_black_hole", "Black Hole"],
      ]),
    });
    const page = planetPage({ id: STAR, class: planetClass, size: 30, ...over });
    await land(
      details({
        planets: [
          planet(STAR, "Alpha", {
            class: planetClass,
            star_class: "sc_a",
            size: 30,
            entity_name: over.entity_name ?? undefined,
          }),
        ],
      }),
    );
    await landPage(page);
    const draw = pageOf(STAR);
    draw();
    drawnButton("Edit look").onClick();
    draw();
    return draw;
  }
  const models = (html: string) => tiles(html.split("Landscape ·")[0]);
  const shownModel = () => {
    const { subject } = stills[stills.length - 1];
    return subject?.details.planets.map(({ id, entity_name }) => [id, entity_name]);
  };

  it("offers the models that show on a star, and says its class still sets its colour and light", async () => {
    const draw = await openedStar("pc_a_star");
    const html = draw();
    expect(html).toContain(
      "This only changes how it looks. Its class stays Class A Star and still sets its colour and light.",
    );
    expect(models(html)).toEqual(["Default", "Black Hole", "Crisis Star", "Ringing"]);
    const tile = (label: string) =>
      new RegExp(`<li [^>]*title="${label}".*?</li>`).exec(html)?.[0] ?? "";
    expect(tile("Default")).toContain('src="tex:sprite:GFX_pc_a_star"');
    expect(tile("Black Hole")).toContain('src="tex:sprite:GFX_pc_black_hole"');
    expect(tile("Crisis Star")).toContain("No picture of this one");
    expect(tile("Ringing")).toContain("No picture of this one");
    expect(html).not.toContain('type="checkbox"');
    expect(html).toContain("Landscape on the star&#x27;s screen");
  });

  it("pictures the star alone with what is chosen, and saves its model and landscape as one edit", async () => {
    const draw = await openedStar("pc_a_star");
    expect(shownModel()).toEqual([[STAR, undefined]]);
    choose("Black Hole");
    draw();
    expect(shownModel()).toEqual([[STAR, "hole_entity"]]);
    choose("Junkheap");
    draw();
    await submit();
    expect(mockedIpc.applyOp).toHaveBeenCalledWith(
      expect.objectContaining({
        type: "Batch",
        ops: [
          { type: "SetBodyModel", body: STAR, entity: "hole_entity" },
          { type: "SetBodyLandscape", body: STAR, landscape: "pc_junkheap" },
        ],
      }),
    );
  });

  it("offers a brown dwarf the planets' models", async () => {
    const draw = await openedStar("pc_t_star");
    expect(models(draw())).toEqual(["Default", "Arctic 2", "Wreck"]);
  });

  it("leaves out the model a star's class has already", async () => {
    const draw = await openedStar("pc_black_hole");
    expect(models(draw())).toEqual(["Default", "Crisis Star", "Ringing"]);
  });

  it("offers a star whose class the install lacks the star models, and never the planets'", async () => {
    const html = (await openedStar("pc_of_a_mod_off"))();
    expect(models(html)).toEqual(["Default", "Black Hole", "Crisis Star", "Ringing"]);
    expect(html).toContain("still sets its colour and light");
  });

  it.each([
    ["pc_a_star", "Crisis Star", true],
    ["pc_a_star", "Black Hole", false],
    ["pc_a_star", "Ringing", true],
    ["pc_a_star", null, false],
    ["pc_ringing_star", null, true],
  ])("says whether the picture of a %s with %s leaves rays out: %s", async (star, model, left) => {
    const draw = await openedStar(star);
    if (model !== null) choose(model);
    expect(draw().includes("This model&#x27;s rays are only visible in the game.")).toBe(left);
  });

  it("names a model from elsewhere, and Default takes it off", async () => {
    const draw = await openedStar("pc_a_star", { entity_name: "tunnel_star_entity" });
    expect(lookLine(draw())).toBe("Tunnel Star model");
    choose("Default");
    draw();
    await submit();
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "SetBodyModel",
      body: STAR,
      entity: null,
    });
  });
});

describe("a planet's pictures", () => {
  const view = planetClassView("pc_x", false);
  const world = { id: 7, class: "pc_x", entity: 2, culture: "avian_01" };
  const DEFAULT = { model: null, ring: true };
  const WRECK = { model: "wreck_entity", ring: true };

  /** A picture that has room for a ring and shows its own. */
  const dressed = (key: string) => ({ key, framed: true, ring: false });
  /** A picture the planet fills, with a ring drawn round it where `ring`. */
  const bare = (key: string, ring = false) => ({ key, framed: false, ring });

  it("show which of its class's models the planet has, then the class's first", () => {
    const numbered = { ...view, models: 3, icon_sprite: "GFX_x" };
    expect(modelThumb(world, numbered, null)).toEqual([
      "planet_disc:pc_x:model3",
      "planet_disc:pc_x",
      "sprite:GFX_x",
    ]);
    expect(planetPictures(world, numbered, DEFAULT)).toEqual([
      dressed("planet_disc:pc_x:model3:ring:haze:pc_x:px512"),
      dressed("planet_disc:pc_x:ring:haze:pc_x:px512"),
      bare("sprite:GFX_x", true),
    ]);
  });

  it("break a shattered world as its id does, with a ring of their own", () => {
    const shattered = { ...view, shattered: true };
    const shards = "planet_disc_shattered:pc_x:7";
    expect(planetPictures(world, shattered, DEFAULT)).toEqual([bare(shards, true)]);
    expect(planetPictures(world, shattered, { ...DEFAULT, ring: false })).toEqual([bare(shards)]);
    expect(planetPictures(world, shattered, WRECK)).toEqual([
      dressed("planet_model:wreck_entity:ring:haze:pc_x:px512"),
      bare("model:none:wreck_entity:px512", true),
      bare(shards, true),
    ]);
  });

  it("show a habitat in its owner's culture, then its icon, and a ring world segment bare", () => {
    const habitat = {
      ...view,
      flat_art: true,
      icon_sprite: "GFX_habitat",
      body_model: "orbital_habitat_01_entity",
    };
    expect(planetPictures(world, habitat, DEFAULT)).toEqual([
      bare("model:avian_01:orbital_habitat_01_entity:px512"),
      bare("sprite:GFX_habitat", true),
    ]);
    expect(planetPictures(world, { ...habitat, ringworld: true }, DEFAULT)[0]).toEqual(
      bare("model:none:orbital_habitat_01_entity:px512"),
    );
  });

  it("show the model chosen for a habitat in 3D, and a planet's, which has nothing in 3D, as that planet", () => {
    const habitat = { ...view, flat_art: true, body_model: "orbital_habitat_01_entity" };
    expect(modelThumb(world, habitat, "wreck_entity")).toEqual([
      "model:avian_01:wreck_entity:px128",
      "planet_model:wreck_entity",
    ]);
    expect(planetPictures(world, habitat, WRECK)).toEqual([
      bare("model:avian_01:wreck_entity:px512"),
      dressed("planet_model:wreck_entity:ring:haze:pc_x:px512"),
    ]);
  });

  it("show a model with no surface in 3D, with the planet's ring, and one with neither as its class", () => {
    const iconed = { ...view, icon_sprite: "GFX_x" };
    expect(modelThumb(world, iconed, "wreck_entity")).toEqual([
      "planet_model:wreck_entity",
      "model:none:wreck_entity:px128",
      "planet_disc:pc_x",
      "sprite:GFX_x",
    ]);
    expect(planetPictures(world, iconed, WRECK)).toEqual([
      dressed("planet_model:wreck_entity:ring:haze:pc_x:px512"),
      bare("model:none:wreck_entity:px512", true),
      dressed("planet_disc:pc_x:ring:haze:pc_x:px512"),
      bare("sprite:GFX_x", true),
    ]);
  });

  it("show the icon of a class drawn from it", () => {
    const flat = { ...view, flat_art: true, icon_sprite: "GFX_broken" };
    expect(planetPictures(world, flat, DEFAULT)).toEqual([bare("sprite:GFX_broken", true)]);
  });

  it("ask for the surface of a model on a habitat only once it has nothing to show in 3D", async () => {
    const habitat = { ...view, key: "pc_arctic", body_model: "orbital_habitat_01_entity" };
    useGameDataStore.setState({ planetClasses: new Map([["pc_arctic", habitat]]) });
    unmade.add("model:none:arctic_02_entity:px128");
    await openedLook({ entity_name: "wreck_entity" });
    expect(asked).toContain("model:none:wreck_entity:px128");
    expect(asked).toContain("model:none:wreck_entity:px512");
    expect(asked.filter((key) => key.startsWith("planet_model:wreck_entity"))).toEqual([]);
    expect(asked).toContain("planet_model:arctic_02_entity");
  });
});
