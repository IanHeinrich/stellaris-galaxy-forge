import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { CountryNode } from "../../../../generated/CountryNode";
import { countryNode, OPEN_RESULT } from "../../../../store/fixture";

// The emblem comes from the map's texture cache, which no test renderer can fill.
vi.mock("../../../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../../../test/zustandSnapshot"));

import { bindStores } from "../../../../store/bindStores";
import { holdPage, pagesSettled, refusePage } from "../../../../store/pages/pageFixture";
import { usePageStore } from "../../../../store/pages/pageStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useInspectorStore, type Entry, type InspectorTab } from "../../../../store/inspectorStore";
import { useEmpireLookStore } from "../../../../store/pickers/empireLookStore";
import { armSession, resetStores } from "../../../../store/storeFixture";
import { empireSpecies } from "../../../../test/builders";
import { shown } from "../../../../test/elements";
import { openWith } from "../../../../test/session";
import { drawnBy, drawnButton, lastDrawn } from "../../../../test/drawn";
import { Icon } from "../../../parts";
import { openPageFold } from "../../usePageFold";
import { CountryView } from "./CountryView";
import { mockedIpc } from "../../../../test/ipc";

bindStores();

/** An empire of a 4.4 save, with no map colours. */
const EMPIRE = countryNode();

/** The same empire in a 4.5 save, with a map border and fill of its own. */
const CHOSEN: CountryNode = {
  ...EMPIRE,
  use_map_color: true,
  painted_border: "intense_red",
  painted_fill: "light_pink",
  has_map_colors: true,
};

/** The 4.5 empire with a flag the save gives in full. */
const FLAGGED: CountryNode = {
  ...CHOSEN,
  colors: ["intense_red", "light_pink", "intense_red", "light_pink"],
  flag_icon: { category: "pointy", file: "flag_pointy_2.dds" },
  flag_background: { category: "backgrounds", file: "flag_bg_plain.dds" },
};

/** What the page opens with folded. */
const FOLDS = ["country.about"];

const PAGE: Entry = { ref: { kind: "country", id: EMPIRE.id }, label: "Test Empire" };

const openSaveWith = (country: CountryNode) =>
  openWith(OPEN_RESULT, { galaxy: { countries: [country] } });

/**
 * The country's page on `tab`, drilled onto from a system as the stack always has one under it,
 * with its folded parts `open`.
 */
function page(tab: InspectorTab, open: readonly string[] = FOLDS): string {
  useInspectorStore.setState({
    stack: [{ ref: { kind: "system", id: 1 }, label: "Sol" }, PAGE],
    tab,
  });
  open.forEach(openPageFold);
  return renderToStaticMarkup(<CountryView entry={PAGE} />);
}

beforeEach(() => {
  resetStores();
  armSession();
  usePageStore.getState().clear();
  useGameDataStore.setState({
    status: "ready",
  });
});

describe("an empire's Overview", () => {
  it.each([
    ["stored", "This empire's resources could not be read: disk full Try again"],
    ["leaders", "This empire's leaders could not be read: disk full Try again"],
    ["government", "This empire's government could not be read: disk full Try again"],
    ["empireSpecies", "This empire's species could not be read: disk full Try again"],
  ] as const)("says why its %s could not be read, and reads them again", async (kind, line) => {
    await openSaveWith(EMPIRE);
    refusePage(kind, EMPIRE.id, "disk full");
    mockedIpc.getStoredResources.mockResolvedValue([]);
    mockedIpc.getLeaders.mockResolvedValue([]);
    mockedIpc.getGovernment.mockResolvedValue(null);
    mockedIpc.getEmpireSpecies.mockResolvedValue([]);
    expect(shown(drawnBy(() => page("overview")))).toContain(line);

    drawnButton("Try again").onClick();
    await pagesSettled();
    expect(shown(page("overview"))).not.toContain("could not be read");
  });

  it("keeps the Origin row, saying it could not be read, and gives each block its title", async () => {
    await openSaveWith(EMPIRE);
    for (const kind of ["stored", "leaders", "government", "empireSpecies"] as const) {
      refusePage(kind, EMPIRE.id, "disk full");
    }
    const text = shown(page("overview"));
    expect(text).toContain("Origin Could not be read: disk full Try again");
    for (const title of ["Stored resources", "Leaders", "Government", "Species"]) {
      expect(text).toMatch(new RegExp(`${title} This empire's \\w+ could not be read`));
    }
  });

  it("lists the species of its pops", async () => {
    await openSaveWith(EMPIRE);
    const korinth = empireSpecies({ pops: 30 });
    holdPage("empireSpecies", EMPIRE.id, [korinth]);
    expect(shown(page("overview"))).toContain("Species · 1 Korinth Founder species 30 pops");
  });

  it("heads with the flag, the name and what the empire is, over a button for the window", async () => {
    await openSaveWith(FLAGGED);
    const flag = "empire_flag:flag_bg_plain.dds:pointy/flag_pointy_2.dds";
    const head = () => shown(drawnBy(() => page("overview", []))).split(" ▸ ")[0];
    expect(head()).toBe("Test Empire 2 systems · #7 Edit name, flag and colours");
    const icon = lastDrawn(({ type }) => type === Icon, "the flag");
    expect(icon.keys).toEqual([`${flag}:intense_red,light_pink,intense_red,light_pink`]);

    drawnButton("Edit name, flag and colours").onClick();
    expect(useEmpireLookStore.getState().country).toBe(FLAGGED.id);
  });

  it("folds the rare sections, each saying what it holds", async () => {
    await openSaveWith({
      ...EMPIRE,
      flags: [{ name: "story_started", value: { kind: "plain", date: 0 } }],
    });
    const folded = shown(page("overview", []));
    expect(folded).toMatch(/▸ Script flags 1 ▸ About Capital .* editable/);
    expect(folded).not.toContain("story_started");
    const open = shown(page("overview", ["country.flags"]));
    expect(open).toContain("▾ Script flags 1 story_ started");
  });

  it("says what the empire is, and how to tell what can be edited", async () => {
    await openSaveWith(CHOSEN);

    const html = page("overview");
    expect(html).toContain("Test Empire");
    expect(html).toContain('title="Select the capital system"');
    expect(html).toContain("2 systems");
    expect(html).toContain("editable · plain text is information");
  });

  it("keeps the generic view on the Data tab", async () => {
    await openSaveWith(CHOSEN);

    const html = page("data");
    expect(html).not.toContain("Edit name, flag and colours");
    expect(html).toContain("#7");
  });
});

describe("a pre-FTL civilisation's age", () => {
  it("shows the age by the name the game gives it", async () => {
    await openSaveWith({ ...CHOSEN, country_type: "primitive", preftl_age: "stone_age" });
    useGameDataStore.setState({ names: new Map([["stone_age", "Stone Age"]]) });

    const html = page("overview");
    expect(html).toContain("Age");
    expect(html).toContain("Stone Age");
  });

  it("reads the age's key until game data names it", async () => {
    await openSaveWith({ ...CHOSEN, country_type: "primitive", preftl_age: "late_medieval_age" });

    expect(page("overview")).toContain("Late medieval age");
  });

  it("has no age row for an empire", async () => {
    await openSaveWith(CHOSEN);

    expect(page("overview")).not.toContain("Stone Age");
    expect(page("overview")).not.toMatch(/>Age</);
  });
});
