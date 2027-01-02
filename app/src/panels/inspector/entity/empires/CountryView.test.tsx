import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { CountryNode } from "../../../../generated/CountryNode";
import { countryNode, editResult, OPEN_RESULT } from "../../../../store/fixture";

// The emblem comes from the map's texture cache, which no test renderer can fill.
vi.mock("../../../useTextureUrl", () => ({
  useTextureUrl: () => undefined,
  useTextureFailed: () => false,
}));
vi.mock("zustand", () => import("../../../../test/zustandSnapshot"));

import { bindStores } from "../../../../store/bindStores";
import { holdPage, pagesSettled, refusePage } from "../../../../store/pages/pageFixture";
import { usePageStore } from "../../../../store/pages/pageStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useInspectorStore, type Entry, type InspectorTab } from "../../../../store/inspectorStore";
import { useEmpireLookStore } from "../../../../store/pickers/empireLookStore";
import { armSession, resetStores } from "../../../../store/storeFixture";
import { empireSpecies, leaderView, name } from "../../../../test/builders";
import { shown } from "../../../../test/elements";
import { openWith } from "../../../../test/session";
import { drawnBy, drawnButton, lastDrawn } from "../../../../test/drawn";
import { TextField } from "../../../EditField";
import { Icon } from "../../../parts";
import { ready } from "../../../../lib/read";
import { CATALOGUE, research } from "../../../../lib/technologies/technologyFixture";
import { useTechnologiesStore } from "../../../../store/pickers/technologiesStore";
import { until } from "../../../../test/wait";
import { CountryView } from "./CountryView";
import { EmpireCard, EmpireRow } from "./overview/EmpireCard";
import { drawPart } from "./partFixture";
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

const PAGE: Entry = { ref: { kind: "country", id: EMPIRE.id }, label: "Test Empire" };

const openSaveWith = (country: CountryNode) =>
  openWith(OPEN_RESULT, { galaxy: { countries: [country] } });

/** The country's page on `tab`, drilled onto from a system as the stack always has one under it. */
function page(tab: InspectorTab): string {
  useInspectorStore.setState({
    stack: [{ ref: { kind: "system", id: 1 }, label: "Sol" }, PAGE],
    tab,
  });
  return renderToStaticMarkup(<CountryView entry={PAGE} />);
}

/** The card or line called `title`, drawn last. */
function rowNamed(title: string): { onOpen(): void } {
  return lastDrawn(({ type, props }) => {
    return (type === EmpireCard || type === EmpireRow) && props.title === title;
  }, title) as never;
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

  it("keeps the Origin row, saying it could not be read, and gives each card its title", async () => {
    await openSaveWith(EMPIRE);
    for (const kind of ["stored", "leaders", "government", "empireSpecies"] as const) {
      refusePage(kind, EMPIRE.id, "disk full");
    }
    const text = shown(page("overview"));
    expect(shown(drawPart(EMPIRE.id, "about"))).toContain(
      "Origin Could not be read: disk full Try again",
    );
    for (const title of ["Resources", "Leaders", "Government", "Species"]) {
      expect(text).toMatch(new RegExp(`${title} This empire's \\w+ could not be read`));
    }
  });

  it("shows the first species of its pops and counts the rest", async () => {
    await openSaveWith(EMPIRE);
    const korinth = empireSpecies({ pops: 30 });
    holdPage("empireSpecies", EMPIRE.id, [korinth, empireSpecies({ id: 90, pops: 2 })]);
    expect(shown(page("overview"))).toContain("Species 2 › Korinth and 1 more");
  });

  it("fills its portraits with envoys once its other leaders are shown", async () => {
    await openSaveWith(EMPIRE);
    const named = (id: number, kind: string) =>
      leaderView({ id, class: kind, name: name(`Leader ${id}`) });
    holdPage("leaders", EMPIRE.id, [named(1, "envoy"), named(2, "scientist"), named(3, "envoy")]);
    const faces = [...page("overview").matchAll(/class="empire-face" title="([^"]*)"/g)];
    expect(faces.map(([, title]) => title)).toEqual(["Leader 2", "Leader 1", "Leader 3"]);
  });

  it("heads with the flag, the name and what the empire is, over a button for the window", async () => {
    await openSaveWith(FLAGGED);
    const flag = "empire_flag:flag_bg_plain.dds:pointy/flag_pointy_2.dds";
    const head = () => shown(drawnBy(() => page("overview"))).split(" Script flags")[0];
    expect(head()).toBe("Test Empire 2 systems Edit name, flag and colours");
    const icon = lastDrawn(({ type }) => type === Icon, "the flag");
    expect(icon.keys).toEqual([`${flag}:intense_red,light_pink,intense_red,light_pink`]);

    drawnButton("Edit name, flag and colours").onClick();
    expect(useEmpireLookStore.getState().country).toBe(FLAGGED.id);
  });

  it("gives script flags and About a line each, which opens their own page", async () => {
    await openSaveWith({
      ...CHOSEN,
      flags: [{ name: "story_started", value: { kind: "plain", date: 0 } }],
    });
    const text = shown(page("overview"));
    expect(text).toMatch(/Script flags 1 › About \S.* ›$/);
    expect(text).not.toContain("story_started");

    rowNamed("Script flags").onOpen();
    expect(useInspectorStore.getState().stack.at(-1)?.ref).toEqual({
      kind: "country_part",
      country: EMPIRE.id,
      part: "flags",
    });
    expect(shown(drawPart(EMPIRE.id, "flags"))).toContain("Script flags story_ started");
    expect(drawPart(EMPIRE.id, "about")).toContain('title="Select the capital system"');
  });

  it("marks what can be changed, and not About", async () => {
    await openSaveWith(EMPIRE);
    const html = page("overview");
    expect(html).toMatch(/Script flags<\/span><span class="empire-opens edits">/);
    expect(html).toMatch(/About<\/span><span class="empire-opens">/);
  });

  it("edits the main resources on their card, and counts the rest", async () => {
    await openSaveWith(EMPIRE);
    useGameDataStore.setState({
      strategicResources: ["energy", "alloys", "sr_zro"].map((key) => ({
        key,
        name: key,
        icon: null,
        max: null,
        source: null,
      })) as never,
    });
    holdPage("stored", EMPIRE.id, [
      { resource: "energy", amount: 120.4 },
      { resource: "sr_zro", amount: 3 },
    ]);
    mockedIpc.applyOp.mockResolvedValue(editResult());
    const html = page("overview");
    expect(shown(html)).toContain("All 3 ›");
    expect(html).not.toContain('aria-label="sr_zro"');
    const field = lastDrawn(
      ({ type, props }) => type === TextField && props.label === "energy",
      "",
    );
    (field.onCommit as (amount: number) => void)(900);
    await until(() =>
      expect(mockedIpc.applyOp).toHaveBeenCalledWith(
        expect.objectContaining({ type: "SetStoredResource", resource: "energy", amount: 900 }),
      ),
    );
  });

  it("opens the technologies window from Research", async () => {
    await openSaveWith(EMPIRE);
    useGameDataStore.setState({ technologies: ready([...CATALOGUE]) });
    holdPage("research", EMPIRE.id, research());
    expect(shown(page("overview"))).toMatch(
      /Research 3 technologies .*Artificial Dragonscales .*Nothing .*Nothing/,
    );
    rowNamed("Research").onOpen();
    expect(useTechnologiesStore.getState().country).toBe(EMPIRE.id);
  });

  it("has no card for what the country can't have", async () => {
    await openSaveWith(EMPIRE);
    for (const kind of ["stored", "research", "relics", "government"] as const) {
      holdPage(kind, EMPIRE.id, null);
    }
    holdPage("empireSpecies", EMPIRE.id, []);
    const text = shown(page("overview"));
    for (const title of ["Resources", "Research", "Relics", "Government", "Species"]) {
      expect(text).not.toContain(title);
    }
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

    expect(drawPart(EMPIRE.id, "about")).not.toContain("Stone Age");
    expect(drawPart(EMPIRE.id, "about")).not.toMatch(/>Age</);
  });
});
