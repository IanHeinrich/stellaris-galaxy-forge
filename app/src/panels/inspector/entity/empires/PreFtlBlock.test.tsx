import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

// Flags and icons come from the map's texture cache, which no test renderer can fill.
vi.mock("../../../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../../../test/zustandSnapshot"));

import type { CountryNode } from "../../../../generated/CountryNode";
import type { Op } from "../../../../generated/Op";
import { SAVE_CAPABILITIES } from "../../../../lib/capabilities";
import { bindStores } from "../../../../store/bindStores";
import { useEditorStore } from "../../../../store/editorStore";
import { usePageStore } from "../../../../store/pages/pageStore";
import { useFileSessionStore } from "../../../../store/fileSessionStore";
import { countryNode, editResult, entityView, name, planetPage } from "../../../../store/fixture";
import { useGalaxyStore } from "../../../../store/galaxyStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useInspectorStore, type Entry } from "../../../../store/inspectorStore";
import { colonyPage, detail } from "../../../../test/builders";
import { openGroups } from "../../../../test/groups";
import { drawnBy, drawnField } from "../../../../test/drawn";
import { mockedIpc } from "../../../../test/ipc";
import { PickerField } from "../../../EditField";
import { details, land, open, resetStores, SYSTEM } from "../../inspectorFixture";
import { SelectionView } from "../../selection/SelectionView";
import { landPage, render, summaryOf, WORLD } from "../bodies/bodyPageFixture";
import { CountryView } from "./CountryView";

bindStores();

const AGES = ["stone_age", "bronze_age", "diesel_age"];
const NOTE = "Old buildings stay until the civilisation next advances.";
const SET = "Set pre-FTL age";

const civilisation = (id: number, age: string, capital_system: number): CountryNode =>
  countryNode({
    id,
    name: name(`Tribe ${id}`),
    name_key: `Tribe ${id}`,
    country_type: "primitive",
    preftl_age: age,
    capital_system,
  });

const KEL = civilisation(26, "stone_age", SYSTEM);
const OTHER = civilisation(27, "bronze_age", 5);
const FAR = civilisation(28, "bronze_age", 6);
const EMPIRE = countryNode({ id: 1 });

const SYSTEM_PAGE: Entry = { ref: { kind: "system", id: SYSTEM }, label: "Alpha Centauri" };
const pageOf = ({ id }: CountryNode): Entry => ({
  ref: { kind: "country", id },
  label: `Tribe ${id}`,
});

/** The op the core builds for an age, as far as the app reads it. */
const ageOp = (country: number, age: string): Op => ({
  type: "SetPreFtlAge",
  country,
  age,
  name: age === "stone_age" ? "Stone Age" : undefined,
  start: { cleared_flags: [], flags: [], deposits: [] },
});

async function openSave(...countries: CountryNode[]): Promise<void> {
  await open("save");
  useGalaxyStore.setState({ countries: new Map(countries.map((c) => [c.id, c])) });
  useGameDataStore.setState({ status: "ready", preFtlAges: AGES });
  mockedIpc.preFtlAgeOp.mockImplementation(async (country, age) => ageOp(country, age));
  mockedIpc.applyOp.mockResolvedValue(editResult());
}

function overview(country: CountryNode): string {
  useInspectorStore.setState({ stack: [SYSTEM_PAGE, pageOf(country)], tab: "overview" });
  return drawnBy(() => renderToStaticMarkup(<CountryView entry={pageOf(country)} />));
}

const settle = () => vi.advanceTimersByTimeAsync(0);
const ageField = () => drawnField(PickerField, SET);

beforeEach(() => {
  vi.useFakeTimers();
  vi.clearAllMocks();
  resetStores();
});

afterEach(() => {
  vi.useRealTimers();
});

describe("a pre-FTL civilisation's page", () => {
  it("offers the ages in the game's order by name, with one note, and its removal", async () => {
    await openSave(KEL);
    useGameDataStore.setState({ names: new Map([["stone_age", "Stone Age"]]) });
    const html = overview(KEL);
    expect(ageField().current.label).toBe("Stone Age");
    expect(ageField().items.map((item) => item.label)).toEqual([
      "Stone Age",
      "Bronze age",
      "Diesel age",
    ]);
    expect(html).toContain(NOTE);
    expect(html).toContain(">Remove civilisation</button>");
    expect(html).not.toContain('<span class="k">Age</span>');
  });

  it("applies the op the core builds for a picked age, and nothing for its own", async () => {
    await openSave(KEL);
    overview(KEL);
    ageField().onPick("bronze_age");
    await settle();
    expect(mockedIpc.applyOp).toHaveBeenCalledExactlyOnceWith(ageOp(26, "bronze_age"));

    ageField().onPick("stone_age");
    await settle();
    expect(mockedIpc.applyOp).toHaveBeenCalledTimes(1);
  });

  it("shows an age the game data doesn't list", async () => {
    const coal = { ...KEL, preftl_age: "coal_age" };
    await openSave(coal);
    overview(coal);
    expect(ageField().current.label).toBe("Coal age");
    expect(ageField().disabledReason).toBeUndefined();
  });

  it("can't pick an age without game data, and says so", async () => {
    await openSave(KEL);
    useGameDataStore.setState({ status: "idle", preFtlAges: [] });
    overview(KEL);
    expect(ageField().current.label).toBe("Stone age");
    expect(ageField().disabledReason).toBe("Load game data to pick an age.");
  });

  it("offers only what the document can do", async () => {
    await openSave(KEL);
    useFileSessionStore.setState({
      capabilities: { ...SAVE_CAPABILITIES, remove_pre_ftl: false },
    });
    expect(overview(KEL)).not.toContain("Remove civilisation");
    useFileSessionStore.setState({
      capabilities: { ...SAVE_CAPABILITIES, remove_pre_ftl: false, pre_ftl_ages: false },
    });
    expect(overview(KEL)).not.toContain(NOTE);
    openGroups("country.about");
    expect(overview(KEL)).toContain('<span class="k">Age</span>');
  });

  it("shows why the core refuses its removal", async () => {
    await openSave(KEL);
    mockedIpc.checkOp.mockImplementation(async (op) =>
      op.type === "DeletePreFtl" ? detail("a refusal") : null,
    );
    overview(KEL);
    await settle();
    expect(overview(KEL)).toMatch(
      /<button[^>]*disabled=""[^>]*title="a refusal"[^>]*>Remove civilisation<\/button>/,
    );
  });

  it("has nothing of it on another country's page", async () => {
    await openSave(EMPIRE);
    const html = overview(EMPIRE);
    expect(html).not.toContain("Pre-FTL civilisation");
    expect(html).not.toContain("Remove civilisation");
  });
});

describe("a removed civilisation's pages", () => {
  const COLONY = { kind: "colony" as const, id: 18 };
  const COLONY_PAGE: Entry = { ref: COLONY, label: "Colony #18" };
  const gone = () =>
    editResult({
      delta: { systems: [], removed_countries: [KEL.id] },
      touched_entities: [
        { kind: "country", id: KEL.id },
        { kind: "planet", id: WORLD },
      ],
    });
  const back = () =>
    editResult({
      delta: { systems: [], countries: [KEL] },
      touched_entities: gone().touched_entities,
    });
  const shown = () => useInspectorStore.getState().stack;

  it("closes the country's on a redo, with what was opened from it", async () => {
    await openSave(KEL, OTHER);
    mockedIpc.undo.mockResolvedValue(back());
    mockedIpc.redo.mockResolvedValue(gone());
    await useEditorStore.getState().undo();
    useInspectorStore.setState({ stack: [SYSTEM_PAGE, pageOf(OTHER)] });
    await useEditorStore.getState().redo();
    expect(shown()).toEqual([SYSTEM_PAGE, pageOf(OTHER)]);

    await useEditorStore.getState().undo();
    useInspectorStore.setState({ stack: [SYSTEM_PAGE, pageOf(KEL), COLONY_PAGE] });
    await useEditorStore.getState().redo();
    expect(shown()).toEqual([SYSTEM_PAGE]);
  });

  it("closes its colony's on a redo, and keeps the planet's", async () => {
    await openSave(KEL);
    const planet: Entry = { ref: { kind: "body", system: SYSTEM, id: WORLD }, label: "Tarkin" };
    useInspectorStore.setState({ stack: [SYSTEM_PAGE, planet, COLONY_PAGE] });
    mockedIpc.getEntity.mockResolvedValue(entityView("colony", { addr: COLONY }));
    usePageStore.getState().request("view", { addr: COLONY, path: [] });
    await settle();
    expect(shown()).toHaveLength(3);

    mockedIpc.getEntity.mockRejectedValue({ kind: "not_found", message: detail("gone") });
    mockedIpc.redo.mockResolvedValue(gone());
    await useEditorStore.getState().redo();
    await settle();
    expect(shown()).toEqual([SYSTEM_PAGE, planet]);
  });
});

describe("a pre-FTL homeworld's page", () => {
  const COLONISED = planetPage({ id: WORLD, owner: KEL.id, colony: colonyPage() });
  const show = async (facts: { pre_ftl: boolean; capital: boolean }) => {
    await openSave(KEL);
    await land(details({ planets: [{ ...summaryOf(COLONISED), ...facts }] }));
    await landPage(COLONISED);
    return render(WORLD);
  };

  it("removes the civilisation in place of the colony", async () => {
    const html = await show({ pre_ftl: true, capital: true });
    expect(html).toContain(">Remove civilisation</button>");
    expect(html).not.toContain("Remove colony");
    expect(mockedIpc.checkOp).toHaveBeenCalledWith({
      type: "DeletePreFtl",
      country: KEL.id,
      leave: { kind: "planet" },
    });
  });

  it.each([
    { what: "an empire's capital", facts: { pre_ftl: false, capital: true } },
    { what: "a civilisation's other colony", facts: { pre_ftl: true, capital: false } },
  ])("keeps the colony's own removal on $what", async ({ facts }) => {
    const html = await show(facts);
    expect(html).toContain(">Remove colony</button>");
    expect(html).not.toContain("Remove civilisation");
  });
});

describe("several systems with pre-FTL civilisations", () => {
  const select = (...ids: number[]) => {
    useEditorStore.setState({ selection: ids });
    return drawnBy(() => renderToStaticMarkup(<SelectionView />));
  };

  it("moves those with a homeworld among them to one age as one step", async () => {
    const third = { ...KEL, id: 29 };
    await openSave(KEL, OTHER, FAR, EMPIRE, third);
    const html = select(SYSTEM, 5);
    expect(html).toContain("3 pre-FTL civilisations");
    expect(ageField().current.label).toBe("Choose…");

    ageField().onPick("bronze_age");
    await settle();
    expect(mockedIpc.applyOp).toHaveBeenCalledExactlyOnceWith({
      type: "Batch",
      description: { key: "ops.set_pre_ftl_ages.key", args: { n: 2, age: "bronze_age" } },
      ops: [ageOp(KEL.id, "bronze_age"), ageOp(third.id, "bronze_age")],
    });
  });

  it("names the age as the game does", async () => {
    await openSave(OTHER, FAR);
    select(5, 6);
    ageField().onPick("stone_age");
    await settle();
    expect(mockedIpc.applyOp).toHaveBeenCalledWith(
      expect.objectContaining({
        description: { key: "ops.set_pre_ftl_ages.named", args: { n: 2, age: "Stone Age" } },
      }),
    );
  });

  it("does nothing when all are at the age picked", async () => {
    await openSave(OTHER, FAR);
    select(5, 6);
    expect(ageField().current.label).toBe("Bronze age");
    ageField().onPick("bronze_age");
    await settle();
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();
  });

  it("is absent without a homeworld among them", async () => {
    await openSave(FAR, EMPIRE);
    expect(select(SYSTEM, 5)).not.toContain(SET);
  });
});
