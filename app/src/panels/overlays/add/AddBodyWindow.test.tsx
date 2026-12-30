import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, expect, it, vi } from "vitest";

vi.mock("zustand", () => import("../../../test/zustandSnapshot"));
vi.mock("../../useTextureUrl", () => ({
  useTextureUrl: ([key]: readonly string[]) => key && `tex:${key}`,
  useFirstMakeable: () => 0,
}));

import type { BodyAsk } from "../../../api/bodies";
import type { PlacedBody } from "../../../generated/PlacedBody";
import type { PlanetSummary } from "../../../generated/PlanetSummary";
import { ready } from "../../../lib/read";
import { useDetailsStore } from "../../../store/detailsStore";
import { openFixtureSave } from "../../../store/editorFixture";
import { editResult } from "../../../store/fixture";
import { useGameDataStore } from "../../../store/gameDataStore";
import { shownNow, useAddBodyStore } from "../../../store/pickers/addBodyStore";
import {
  namedPlanets,
  orbitClasses,
  orbitSystem,
  placedNode,
  planetClassView,
  planetSummary,
  saveBody,
  systemDetails,
} from "../../../test/builders";
import { drawnBrowseKeys, drawnBy, drawnButton, drawnField, lastDrawn } from "../../../test/drawn";
import { mockedIpc } from "../../../test/ipc";
import { stubPrefs } from "../../../test/prefs";
import { until } from "../../../test/wait";
import { BuilderDialog } from "../../browseDialog/BuilderDialog";
import { SelectField } from "../../chrome/tools/SelectField";
import { planetPictures } from "../builders/look";
import { AddBodyWindow } from "./AddBodyWindow";

const PLANET = 2;
const window = () => useAddBodyStore.getState();
const draw = () => drawnBy(() => renderToStaticMarkup(<AddBodyWindow />));
const settled = () => until(() => expect(shownNow(window())).not.toBeNull());
const rows = (html: string) => [...html.matchAll(/id="ab-row-([^"]+)"/g)].map((m) => m[1]);
const groups = (html: string) =>
  [
    ...html.matchAll(
      /<span class="browse-group-label">([^<]+)<\/span>(?:<span class="browse-count">(\d+)<\/span>)?/g,
    ),
  ].map((m) => `${m[1]} ${m[2] ?? ""}`.trim());

const planets = namedPlanets(orbitSystem({ id: 0 }).planets);
const placed = (ask: BodyAsk, over: Partial<PlanetSummary> = {}): PlacedBody => ({
  body: 20,
  system: {
    node: placedNode(0, 0, 0),
    details: systemDetails({
      id: 0,
      planets: [
        ...planets,
        planetSummary({
          id: 20,
          class: ask.class ?? "pc_barren",
          size: ask.size ?? 14,
          ring: ask.look?.ring ?? undefined,
          entity_name: ask.look?.model ?? undefined,
          entity: 1,
          ...over,
        }),
      ],
    }),
    roll: null,
  },
});

const press = (key: string, repeat = false) => {
  draw();
  drawnBrowseKeys()({
    key,
    repeat,
    shiftKey: false,
    ctrlKey: false,
    metaKey: false,
    target: null,
    preventDefault: vi.fn(),
  });
};

beforeEach(async () => {
  stubPrefs(new Map());
  await openFixtureSave();
  const world = (key: string, habitable: boolean) =>
    [key, { ...planetClassView(key, false), habitable }] as const;
  const barren = { key: "pc_barren", name: "Barren World", min_size: 5, max_size: 15 };
  useGameDataStore.setState({
    status: "ready",
    planetClasses: new Map([
      ...orbitClasses(),
      world("pc_desert", true),
      world("pc_gaia", true),
      world("pc_barren", false),
    ]),
    addedPlanetClasses: ready([
      { key: "pc_desert", name: "Desert World", min_size: 12, max_size: 25 },
      { key: "pc_gaia", name: "Gaia World", min_size: 12, max_size: 25, special: true },
      barren,
      { key: "pc_asteroid", name: "Asteroid", min_size: 5, max_size: 5 },
    ]),
    addedMoonClasses: ready([barren]),
    planetModels: ready([{ entity: "wreck_entity", label: "Wreck", classes: [] }]),
    planetLandscapes: ready([]),
  });
  useDetailsStore.setState({ details: new Map([[0, systemDetails({ id: 0, planets })]]) });
  mockedIpc.showNewBody.mockReset().mockImplementation((ask) => Promise.resolve(placed(ask)));
  mockedIpc.addBody.mockReset().mockResolvedValue({
    edit: editResult(),
    planets: [20],
    megastructures: [],
    ambient_objects: [],
  });
});

it("lists a random planet and every class, in groups with their counts", async () => {
  window().noteRecent("pc_gaia");
  window().openAt(0, { at: { radius: 148, angle: 0 } });
  await settled();
  const html = draw();
  expect(html).toContain('aria-label="Add a planet"');
  expect(rows(html)).toEqual(["random", "pc_desert", "pc_gaia", "pc_barren", "pc_asteroid"]);
  expect(groups(html)).toEqual([
    "All 4",
    "Recent 1",
    "Habitable 1",
    "Special worlds 1",
    "Uninhabitable 1",
    "Asteroids 1",
  ]);
  expect(html).toContain("Habitable · size 12 to 25");
  expect(html).toContain("Not habitable · size 5 to 15");
  expect(html).toMatch(/Orbit 148 around [^<]+</);

  window().setGroup("special");
  expect(rows(draw())).toEqual(["pc_gaia"]);
  window().setGroup(null);
  window().setQuery("bar");
  expect(rows(draw())).toEqual(["pc_barren"]);
  window().setQuery("ran");
  expect(rows(draw())).toEqual(["random"]);
});

it("offers a size, ring and look for a class, and none of them for a random planet", async () => {
  window().openAt(0);
  await settled();
  const random = draw();
  expect(random).not.toContain('type="range"');
  expect(random).not.toContain("Give it a ring");
  expect(random).not.toContain("Choose look…");
  expect(random).toContain("size 14");

  window().highlight("pc_desert");
  await settled();
  const html = draw();
  expect(html).toContain('min="1" max="50"');
  expect(html).toContain('class="usual-slider" style="--from:0.224');
  expect(html).toContain("In the game: 12 to 25");
  const randomSize = /<input type="checkbox"( checked="")?\/>Random size/;
  expect(html.match(randomSize)?.[1]).toBeDefined();
  window().setSize(30);
  await settled();
  const sized = draw();
  expect(sized.match(randomSize)).not.toBeNull();
  expect(sized.match(randomSize)?.[1]).toBeUndefined();
  expect(html).toContain("Give it a ring");
  expect(html).toContain("Choose look…");
  const view = useGameDataStore.getState().planetClasses.get("pc_desert");
  const [{ key }] = planetPictures({ id: 20, class: "pc_desert", entity: 1 }, view, {
    model: null,
    ring: false,
  });
  expect(html).toContain(`src="tex:${key}"`);

  window().highlight("pc_asteroid");
  await settled();
  const asteroid = draw();
  expect(asteroid).toContain('min="1" max="50"');
  expect(asteroid).toContain("In the game: 5<");
  expect(asteroid).toContain("Random size");
  expect(asteroid).not.toContain("Give it a ring");
});

it("goes round the star or any planet that takes moons, with a moon's classes and title", async () => {
  window().openAt(0);
  await settled();
  draw();
  const around = drawnField(SelectField as never, "Around") as unknown as {
    choices: { value: string }[];
    onChange(value: string): void;
  };
  expect(around.choices.map(({ value }) => value)).toEqual(["star", "2", "5"]);
  around.onChange(String(PLANET));
  await settled();
  const html = draw();
  expect(html).toContain('aria-label="Add a moon"');
  expect(rows(html)).toEqual(["random", "pc_barren"]);
  expect(html).toContain("Moon of P2");
  window().highlight("pc_barren");
  expect(draw()).not.toContain("Give it a ring");
});

it("names the star a planet goes round where the system has several", async () => {
  const around = () =>
    (
      drawnField(SelectField as never, "Around") as unknown as {
        choices: { value: string; label?: string; text?: string }[];
      }
    ).choices[0];
  const show = (...stars: PlanetSummary[]) => {
    const list = namedPlanets([...stars, ...orbitSystem({ id: 0 }).planets.slice(1)]);
    useDetailsStore.setState({
      details: new Map([[0, systemDetails({ id: 0, planets: list })]]),
    });
    return draw();
  };
  const [star] = orbitSystem({ id: 0 }).planets;
  const second = saveBody(7, "pc_g_star", [0, 150], 150, 20);
  window().openAt(0, { at: { radius: 148, angle: 0 } });
  await settled();
  expect(show(star)).toContain("Orbit 148 around Sol");
  expect(around()).toEqual({ value: "star", label: "entity.orbit.the_star" });
  expect(show(star, second)).toContain("Orbit 148 around P1");
  expect(around()).toEqual({ value: "star", text: "P1" });
  // With every star off the centre, what it goes round is the system itself.
  expect(show(saveBody(1, "pc_g_star", [0, -90], 90, 30), second)).toContain(
    "Orbit 148 around Sol",
  );
  expect(around()).toEqual({ value: "star", text: "Sol" });
});

it("chooses a look on a second page, which Back leaves unchanged and Confirm look keeps", async () => {
  window().openAt(0);
  window().highlight("pc_desert");
  await settled();
  draw();
  drawnButton("Choose look…").onClick();
  const page = draw();
  expect(page).toContain('aria-label="Choose a look"');
  expect(page).toContain("This only changes how it looks.");
  expect(page).toContain("<h2>Model · Random</h2>");
  expect(page).not.toContain("Default");
  expect(page).not.toContain(">Ring<");

  const pick = () => {
    const tile = lastDrawn(
      ({ type, props }) => type === "li" && props.title === "Wreck",
      "the Wreck tile",
    ) as { onClick(): void };
    tile.onClick();
  };
  pick();
  expect(draw()).toContain("<h2>Model · Wreck</h2>");
  drawnButton("Back").onClick();
  expect(draw()).not.toContain("Choose a look");
  expect(window().look.model).toBeNull();

  drawnButton("Choose look…").onClick();
  draw();
  pick();
  draw();
  const { onSubmit } = lastDrawn(({ type }) => type === BuilderDialog, "the look page") as {
    onSubmit(): void;
  };
  onSubmit();
  await settled();
  expect(draw()).toContain("Wreck model");
  expect(window().shown?.ask.look?.model).toBe("wreck_entity");
});

it("moves with the arrows and places with Enter, but not with a held key's repeats", async () => {
  window().openAt(0, { at: { radius: 148, angle: 0 } });
  await settled();
  press("ArrowDown");
  expect(window().highlighted).toBe("pc_desert");
  await settled();
  press("Enter", true);
  expect(mockedIpc.addBody).not.toHaveBeenCalled();
  press("Enter");
  await until(() => expect(window().system).toBeNull());
  expect(mockedIpc.addBody.mock.calls).toEqual([[window().shown?.ask ?? expect.anything()]]);
  expect(draw()).toBe("");
});

it("says why a body can't be placed there, and turns Place off", async () => {
  mockedIpc.showNewBody.mockRejectedValue({
    kind: "op",
    message: { key: "ops.refused", args: {}, text: "Nothing fits there." } as never,
  });
  window().openAt(0, { at: { radius: 148, angle: 0 } });
  await until(() => expect(window().failed).not.toBeNull());
  draw();
  expect(drawnButton("Place").disabled).toBe(true);
});

it("says a planet with no place goes where the map is clicked, and a moon where it goes", async () => {
  window().openAt(0);
  await settled();
  const html = draw();
  expect(html).toContain("Place it, then click where it goes in the system view.");
  expect(html).not.toContain('aria-label="Where it goes in the system"');
  expect(html).not.toMatch(/Orbit \d+ around/);
  window().setAround(PLANET);
  await settled();
  const moon = draw();
  expect(moon).not.toContain("then click where it goes");
  expect(moon).toContain('aria-label="Where it goes in the system"');
  expect(drawnButton("Place").disabled).toBe(false);
  window().setAround(null);
  await settled();
  draw();
  drawnButton("Place on the map").onClick();
  await until(() => expect(window().waiting).not.toBeNull());
  expect(draw()).toBe("");
  expect(mockedIpc.addBody).not.toHaveBeenCalled();
});
