import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../../useTextureUrl", () => ({
  useTextureUrl: (keys: string[]) => keys[0],
  useTextureFailed: () => false,
}));
vi.mock("zustand", () => import("../../../../test/zustandSnapshot"));
vi.mock("../../useHoverCard", () => import("../../../../test/hoverCard"));

import type { SpeciesView } from "../../../../generated/SpeciesView";
import { SAVE_CAPABILITIES } from "../../../../lib/capabilities";
import { bindStores } from "../../../../store/bindStores";
import { useEditorStore } from "../../../../store/editorStore";
import { pagesSettled, staleAsks } from "../../../../store/pages/pageFixture";
import { usePageStore } from "../../../../store/pages/pageStore";
import { useFileSessionStore } from "../../../../store/fileSessionStore";
import { countryNode, editResult, OPEN_RESULT } from "../../../../store/fixture";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useInspectorStore, type Entry } from "../../../../store/inspectorStore";
import { armSession, resetStores } from "../../../../store/storeFixture";
import { useSpeciesTraitPickerStore } from "../../../../store/leaders/traitPickerStore";
import { speciesTraitView as trait, speciesView } from "../../../../test/builders";
import { drawnBy, drawnButton, lastDrawn } from "../../../../test/drawn";
import { shown } from "../../../../test/elements";
import { hover } from "../../../../test/hoverCard";
import { mockedIpc } from "../../../../test/ipc";
import { openWith } from "../../../../test/session";
import { PickerWindows } from "../../../../test/pickerWindows";
import { offeredRows, windowList } from "../../../../test/windowText";
import { until } from "../../../../test/wait";
import { HoverCard, HoverCardBody } from "../../HoverCard";
import { Inspector } from "../../Inspector";

bindStores();

const literal = (key: string) => ({ key, literal: true, variables: [] });
const HOME = countryNode({ id: 1, name: literal("Test Empire") });
const CORE = countryNode({ id: 2, name: literal("Zenak Core"), name_key: "Zenak Core" });
const HOME_PAGE: Entry = { ref: { kind: "country", id: 1 }, label: "Test Empire" };

const effects = (...lines: string[]) => [
  { heading: null, who: [], except: [], per_level: false, classes: [], lines },
];
const preference = (key: string, label: string, expected_of: string[], barred: string[]) =>
  trait(`pc_${key}_preference`, label, {
    kind: "climate",
    climate: { type: "preference", expected_of },
    barred_classes: barred,
  });
const beside = { kind: "climate", climate: { type: "beside" } } as const;
const TRAITS = [
  trait("organic", "Organic", { put_back_for: ["HUM"] }),
  trait("rapid_breeders", "Rapid Breeders", {
    kind: "positive",
    opposites: ["trait_slow_breeders"],
    barred_classes: ["ROBOT"],
    effects: effects("§G+10%§! Pop Growth", "+1 Colony"),
  }),
  trait("slow_breeders", "Slow Breeders", {
    kind: "negative",
    opposites: ["trait_rapid_breeders"],
    effects: effects("-10% Pop Growth"),
    description: "They take their time.",
    unlisted: true,
  }),
  trait("double_jointed", "Double Jointed", { kind: "positive", barred_classes: ["HUM"] }),
  trait("sculpted", "Sculpted", { barred_classes: ["HUM"], portraits: ["statue"] }),
  trait("inner_working", "Inner Working", { hidden: true }),
  preference("ocean", "Ocean Preference", ["HUM"], ["ROBOT", "SWARM"]),
  preference("tundra", "Tundra Preference", ["HUM"], ["ROBOT", "SWARM"]),
  preference("dry", "Dry Preference", ["ROBOT"], ["HUM", "SWARM"]),
  trait("auto_hab_preference", "Automatic Preference", beside),
  trait("pc_tomb_preference", "Tomb Preference", { ...beside, hidden: true }),
];
const OCEAN = "trait_pc_ocean_preference";
const NO_CLIMATE = "Without a climate preference, habitability is lower on most planets.";
const ONE_CLIMATE = "A species usually has one climate preference";
const not = (other: string) => `The game doesn't offer this with ${other}`;

function draw(): string {
  return drawnBy(() =>
    renderToStaticMarkup(
      <>
        <Inspector />
        <PickerWindows />
      </>,
    ),
  );
}

/** The page of the species `over` describes, opened from an empire's once it is read. */
async function pageOf(over: Partial<SpeciesView>): Promise<string> {
  const species = speciesView(over);
  mockedIpc.getSpecies.mockResolvedValue(species);
  usePageStore.getState().clear();
  useSpeciesTraitPickerStore.getState().reset();
  usePageStore.getState().request("species", species.id);
  await pagesSettled();
  useInspectorStore.setState({
    stack: [HOME_PAGE, { ref: { kind: "species", id: species.id }, label: "as opened" }],
    tab: "overview",
  });
  return draw();
}

/** An edit or undo of species 5 has landed, after which it has `traits`. */
async function rereads(traits: string[]): Promise<string> {
  mockedIpc.getSpecies.mockResolvedValue(speciesView({ traits }));
  expect(staleAsks("species")).toContain(5);
  usePageStore.getState().request("species", 5);
  await pagesSettled();
  return draw();
}

const EDITED = editResult({ touched_entities: [{ kind: "species", id: 5 }] });
const removals = (html: string) => html.match(/(?<=aria-label="Remove )[^"]+(?=")/g) ?? [];
const count = (html: string, text: string) => shown(html).split(text).length - 1;

beforeEach(async () => {
  hover.shown = false;
  resetStores();
  armSession();
  mockedIpc.getSpeciesFace.mockResolvedValue({ key: "portrait:korinth", exact: false });
  const meta = OPEN_RESULT.meta && { ...OPEN_RESULT.meta, version: "Pegasus v4.6.2" };
  await openWith(OPEN_RESULT, { meta, galaxy: { countries: [HOME, CORE] } });
  useGameDataStore.setState({
    status: "ready",
    speciesTraits: new Map(TRAITS.map((view) => [view.key, view])),
    names: new Map([["HUM", "Humanoid"]]),
  });
});

describe("a species' page", () => {
  it("heads with its face, name, class and pops, under the crumb of the page it came from", async () => {
    const html = await pageOf({ name: literal("Korinth"), pops: 23400 });
    expect(shown(html)).toContain("Galaxy › Test Empire › Korinth");
    expect(shown(html)).toContain("Korinth #5 Humanoid 23,400 pops");
    expect(html).toContain("portrait:korinth");
  });

  it("lists traits in file order, a repeated one per line, each with its card", async () => {
    hover.shown = true;
    const html = await pageOf({
      traits: ["trait_slow_breeders", OCEAN, "trait_slow_breeders"],
    });
    expect(shown(html)).toContain("Traits · 3");
    expect(removals(html)).toEqual(["Slow Breeders", "Ocean Preference", "Slow Breeders"]);
    expect(lastDrawn((el) => el.type === HoverCard, "the last card").item).toMatchObject({
      label: "Slow Breeders",
      category: "Negative trait",
      sections: [{ heading: null, lines: ["-10% Pop Growth"] }],
      note: "May have other effects that depend on the planet or the empire.",
      description: "They take their time.",
    });
  });

  it("takes a trait off, one the game data doesn't define too, but not one the game puts back", async () => {
    const html = await pageOf({ traits: ["trait_organic", "trait_from_a_mod", OCEAN] });
    expect(removals(html)).toEqual(["From a mod", "Ocean Preference"]);
    drawnButton("Remove From a mod").onClick();
    await until(() => expect(mockedIpc.applyOp).toHaveBeenCalledTimes(1));
    expect(mockedIpc.applyOp).toHaveBeenCalledWith({
      type: "RemoveSpeciesTrait",
      species: 5,
      trait: "trait_from_a_mod",
    });
    expect(removals(await pageOf({ class: "ROBOT", traits: ["trait_organic"] }))).toEqual([
      "Organic",
    ]);
  });

  it("links the empires with its pops and the versions that have any, each with its difference", async () => {
    const html = await pageOf({
      name: literal("Korinth"),
      pops: 30,
      empires: [
        { country: 1, pops: 1200 },
        { country: 2, pops: 10 },
      ],
      relatives: [
        { id: 265, name: literal("Korinth"), pops: 32593, gained: [], lost: [] },
        {
          id: 469,
          name: literal("Korinth Mutatis"),
          pops: 4,
          gained: ["trait_rapid_breeders"],
          lost: ["trait_slow_breeders"],
        },
        { id: 470, name: literal("Korinth Extinct"), pops: 0, gained: [], lost: [] },
      ],
    });
    expect(shown(html)).toContain(
      "Changes apply in all 2 empires with this species. " +
        "Pops by empire Test Empire 1,200 Zenak Core 10 " +
        "Other versions of Korinth Korinth Same traits as the base species 32,593 pops " +
        "Korinth Mutatis +Rapid Breeders −Slow Breeders 4 pops",
    );
    expect(html).not.toContain("Extinct");
    const rows = (title: string) =>
      lastDrawn(({ props }) => props.title === title && "onOpen" in props, title) as {
        onOpen(): void;
      };
    const open = [rows("Open the species' page"), rows("Open the empire's page")];
    open.forEach((row) => row.onOpen());
    expect(useInspectorStore.getState().stack.map(({ ref }) => ref)).toEqual([
      HOME_PAGE.ref,
      { kind: "species", id: 5 },
      { kind: "species", id: 469 },
      { kind: "country", id: 2 },
    ]);
  });

  it("marks the species its family comes from, and doesn't guess at a difference without it", async () => {
    const version = (id: number) => ({
      id,
      name: literal("Korinth"),
      pops: 9,
      gained: [],
      lost: [],
    });
    const versions = async (relatives: SpeciesView["relatives"]) =>
      shown(await pageOf({ name: literal("Korinth"), base: 2, relatives })).split(
        "versions of ",
      )[1];
    expect(await versions([version(2), version(7)])).toContain(
      "Korinth Korinth Base species 9 pops Korinth Same traits as the base species 9 pops",
    );
    const unread = await versions([version(7), version(8)]);
    expect(unread).toContain("Korinth Korinth #7 9 pops Korinth #8 9 pops");
  });

  it("says nothing of other empires for a species of one", async () => {
    const html = await pageOf({ empires: [{ country: 1, pops: 5 }] });
    expect(html).not.toContain("Changes apply");
    expect(html).not.toContain("Other versions");
  });

  it("shows its traits without buttons where the document takes no trait edits", async () => {
    useFileSessionStore.setState({
      capabilities: { ...SAVE_CAPABILITIES, species_traits: false },
    });
    const empires = [1, 2].map((country) => ({ country, pops: 5 }));
    const html = await pageOf({ traits: [OCEAN, "trait_organic"], empires });
    expect(shown(html)).toContain("Traits · 2 Ocean Preference Organic Pops by empire");
    expect(removals(html)).toEqual([]);
    expect(html).not.toContain("Add trait");
    expect(html).not.toContain("Changes apply");
  });
});

describe("the notes on a species' traits", () => {
  it("name the opposite on both, and say nothing of a trait its class isn't offered", async () => {
    const html = await pageOf({
      traits: ["trait_rapid_breeders", "trait_slow_breeders", "trait_double_jointed", OCEAN],
    });
    expect(shown(html)).toContain(`Rapid Breeders ${not("Slow Breeders")}`);
    expect(shown(html)).toContain(`Slow Breeders ${not("Rapid Breeders")}`);
    expect(count(html, "The game doesn't offer")).toBe(2);
    expect(shown(html)).not.toContain(NO_CLIMATE);
  });

  it.each([
    ["two preferences", [OCEAN, "trait_pc_tundra_preference"], 2],
    ["one written twice", [OCEAN, OCEAN], 0],
    ["one beside the automatic one", [OCEAN, "trait_auto_hab_preference"], 0],
    ["one beside a hidden one", [OCEAN, "trait_pc_tomb_preference"], 0],
  ])("count climate preferences: %s", async (_, traits, notes) => {
    expect(count(await pageOf({ traits }), ONE_CLIMATE)).toBe(notes);
  });

  it.each<[string, Partial<SpeciesView>, boolean]>([
    ["a class expected to have one", {}, true],
    ["a class expected to have another", { class: "ROBOT" }, true],
    ["a class not expected to", { class: "SWARM" }, false],
    ["no class", { class: null }, false],
    ["a trait that isn't of a climate", { traits: ["trait_organic"] }, true],
    ["a preference", { traits: [OCEAN] }, false],
    ["one that stands beside a preference", { traits: ["trait_pc_tomb_preference"] }, false],
    ["a trait the game data lacks", { traits: ["trait_from_a_mod"] }, false],
  ])("say when there is no climate preference: %s", async (_, over, warned) => {
    expect(shown(await pageOf(over)).includes(NO_CLIMATE)).toBe(warned);
  });

  it("don't ask a preference of a save from before 3.13, nor without game data", async () => {
    await pageOf({});
    const { meta } = useFileSessionStore.getState();
    useFileSessionStore.setState({ meta: meta && { ...meta, version: "Caelum v3.12.5" } });
    expect(shown(draw())).not.toContain(NO_CLIMATE);
    useFileSessionStore.setState({ meta });
    expect(shown(draw())).toContain(NO_CLIMATE);
    useGameDataStore.setState({ speciesTraits: new Map() });
    expect(shown(draw())).not.toContain(NO_CLIMATE);
  });
});

describe("the picker of a species' traits", () => {
  async function openPicker(over: Partial<SpeciesView> = {}): Promise<string> {
    await pageOf(over);
    drawnButton("+ Add trait…").onClick();
    await until(() => expect(useSpeciesTraitPickerStore.getState().choices.kind).toBe("ready"));
    return draw();
  }

  it("offers what the species lacks by name, those the game keeps from its class last", async () => {
    const html = await openPicker({ traits: ["trait_organic", OCEAN] });
    expect(offeredRows(html)).toEqual([
      "Automatic Preference",
      "Rapid Breeders",
      "Slow Breeders",
      "Tundra Preference",
      "Double Jointed",
      "Dry Preference",
      "Sculpted",
    ]);
    const text = windowList(html);
    expect(text).toContain("Rapid Breeders +10% Pop Growth, +1 Colony Add");
    expect(text).toContain("Tundra Preference Climate trait Add");
    expect(text).toMatch(/Not offered to this species in the game Double Jointed/);
    expect(offeredRows(await openPicker({ portrait: "statue" })).slice(-3)).toEqual([
      "Tundra Preference",
      "Double Jointed",
      "Dry Preference",
    ]);
    expect(await openPicker({ class: null })).not.toContain("Not offered");
  });

  it("narrows by kind, and searches names and effects", async () => {
    await openPicker();
    const { setChip, setQuery } = useSpeciesTraitPickerStore.getState();
    setChip("negative");
    expect(offeredRows(draw())).toEqual(["Slow Breeders"]);
    setChip("climate");
    expect(offeredRows(draw()).at(-1)).toBe("Dry Preference");
    setChip("All");
    setQuery("pop growth");
    expect(offeredRows(draw())).toEqual(["Rapid Breeders", "Slow Breeders"]);
    expect(lastDrawn((el) => el.type === HoverCardBody, "the first row's card").item).toMatchObject(
      {
        label: "Rapid Breeders",
        category: "Positive trait",
        warn: ["Excludes Slow Breeders"],
      },
    );
    setQuery("nothing like it");
    expect(shown(draw())).toContain("No trait matches");
  });

  it("adds a trait and says so until it is undone, page and rows following both", async () => {
    await openPicker({ traits: [OCEAN] });
    mockedIpc.applyOp.mockResolvedValue(EDITED);
    drawnButton("Add Slow Breeders").onClick();
    await until(() =>
      expect(useSpeciesTraitPickerStore.getState().added).toBe("Added Slow Breeders"),
    );
    expect(mockedIpc.applyOp).toHaveBeenCalledWith({
      type: "AddSpeciesTrait",
      species: 5,
      trait: "trait_slow_breeders",
    });
    /** The page as reread with `traits`, which hands them to the window from an effect no test runs. */
    const reread = async (traits: string[]) => {
      await rereads(traits);
      const { target, open } = useSpeciesTraitPickerStore.getState();
      void open({ ...target!, species: { ...target!.species, traits } });
      return draw();
    };
    const added = await reread([OCEAN, "trait_slow_breeders"]);
    expect(removals(added)).toEqual(["Ocean Preference", "Slow Breeders"]);
    expect(offeredRows(added)).not.toContain("Slow Breeders");
    expect(shown(added)).toContain("Added Slow Breeders");

    mockedIpc.undo.mockResolvedValue(EDITED);
    await useEditorStore.getState().undo();
    expect(useSpeciesTraitPickerStore.getState().added).toBeNull();
    const undone = await reread([OCEAN]);
    expect(removals(undone)).toEqual(["Ocean Preference"]);
    expect(offeredRows(undone)).toContain("Slow Breeders");
  });
});
