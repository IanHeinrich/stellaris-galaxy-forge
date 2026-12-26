import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

// Flags come from the map's texture cache, which no test renderer can fill.
vi.mock("../../../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../../../test/zustandSnapshot"));

import type { PlanetPage } from "../../../../generated/PlanetPage";
import { SAVE_CAPABILITIES } from "../../../../lib/capabilities";
import { t } from "../../../../lib/i18n";
import { bindStores } from "../../../../store/bindStores";
import { useEditorStore } from "../../../../store/editorStore";
import { lastAnswer, usePageStore } from "../../../../store/pages/pageStore";
import { useFileSessionStore } from "../../../../store/fileSessionStore";
import { countryNode, editResult, name, planetPage } from "../../../../store/fixture";
import { useGalaxyStore } from "../../../../store/galaxyStore";
import { useInspectorStore } from "../../../../store/inspectorStore";
import { drawnBy, drawnField } from "../../../../test/drawn";
import { escaped, shown } from "../../../../test/elements";
import { mockedIpc } from "../../../../test/ipc";
import { ToggleField } from "../../../EditField";
import { open, patchSystem, resetStores, SYSTEM } from "../../inspectorFixture";
import { landPage, render, WORLD } from "./bodyPageFixture";

bindStores();

afterEach(() => {
  vi.useRealTimers();
});

const country = (id: number, label: string, system_count: number) =>
  countryNode({ id, name: name(label), name_key: label, system_count });

const COUNTRIES = [
  country(0, "Terran Federation", 1),
  country(1, "Tzynn Empire", 2),
  country(2, "Blorg Commonality", 9),
];

const PLAYER = 0;
const OWNED = escaped(t("entity.surveys.owned", { empire: "Tzynn Empire" }));
const WAITS = escaped(t("entity.surveys.anomaly_waits"));

/** Opens a save whose player is country 0, with the world's page landed as `over` has it. */
async function openWorld(over: Partial<PlanetPage>): Promise<string> {
  await open("save");
  const { galaxy } = useGalaxyStore.getState();
  useGalaxyStore.setState({
    galaxy: { ...galaxy!, player_country: PLAYER },
    countries: new Map(COUNTRIES.map((c) => [c.id, c])),
  });
  await landPage(planetPage({ id: WORLD, class: "pc_arctic", ...over }));
  return draw();
}

const draw = () => drawnBy(() => render(WORLD));
/** The checkbox of `empire`, in the open section. */
const tick = (empire: string) => drawnField(ToggleField, empire);
/** The empires listed with a checkbox, each after `+ ` where it is ticked. */
const ticks = (html: string) =>
  [
    ...html.matchAll(
      /class="pl-surveyor"><label[^>]*><input type="checkbox"( checked="")?.*?([^>]+)<\/label>/g,
    ),
  ].map(([, checked, empire]) => (checked === undefined ? empire : `+ ${empire}`));

/** Opens the section, as a click on its heading does. */
const openSection = () => useInspectorStore.setState({ sections: { "planet.surveyors": false } });

beforeEach(() => {
  vi.useFakeTimers();
  vi.clearAllMocks();
  resetStores();
});

describe("Surveyed by on a save body's page", () => {
  it("is one line that says how many empires did, and opens to a checkbox for each", async () => {
    const closed = await openWorld({ surveyed_by: 1, surveyors: [1] });
    expect(shown(closed)).toContain("Surveyed by · 1 of 3 empires");
    expect(ticks(closed)).toEqual([]);

    openSection();
    expect(ticks(draw())).toEqual(["+ Tzynn Empire", "Terran Federation", "Blorg Commonality"]);

    mockedIpc.applyOp.mockResolvedValue(editResult());
    tick("Tzynn Empire").onChange(false);
    await vi.advanceTimersByTimeAsync(0);
    expect(mockedIpc.applyOp).toHaveBeenCalledExactlyOnceWith({
      type: "SetSurveyed",
      country: 1,
      body: WORLD,
      surveyed: false,
    });
  });

  it("lists a surveyor the empire list leaves out, so its survey can be taken off", async () => {
    await openWorld({ surveyed_by: 1, surveyors: [40, 1] });
    openSection();
    expect(ticks(draw())).toEqual([
      "+ Tzynn Empire",
      "+ #40",
      "Terran Federation",
      "Blorg Commonality",
    ]);
  });

  it("ticks the empire an edit adds, though the edit names only that empire, and unticks it on undo", async () => {
    await openWorld({ surveyed_by: 1, surveyors: [1] });
    openSection();
    draw();
    const page = lastAnswer(usePageStore.getState().held, "planet", WORLD)!;
    const touched = editResult({ touched_entities: [{ kind: "country", id: PLAYER }] });
    // The open page reads itself again as soon as the edit lands.
    const answers = (surveyors: number[]) =>
      mockedIpc.getPlanetPage.mockResolvedValueOnce({ ...page, surveyors });

    mockedIpc.applyOp.mockResolvedValue(touched);
    answers([PLAYER, 1]);
    tick("Terran Federation").onChange(true);
    await vi.advanceTimersByTimeAsync(0);
    expect(mockedIpc.applyOp).toHaveBeenCalledExactlyOnceWith({
      type: "SetSurveyed",
      country: PLAYER,
      body: WORLD,
      surveyed: true,
    });
    expect(ticks(draw())).toContain("+ Terran Federation");

    mockedIpc.undo.mockResolvedValue(touched);
    answers([1]);
    await useEditorStore.getState().undo();
    await vi.advanceTimersByTimeAsync(0);
    expect(ticks(draw())).toContain("Terran Federation");
  });

  it("says an owned system counts as surveyed, and that adding finds no waiting anomaly", async () => {
    const waiting = { category: "burning_world_cat", found_by: [] };
    openSection();
    const html = await openWorld({ surveyors: [], anomaly: waiting });
    expect(html).not.toContain(OWNED);
    expect(html).toContain(WAITS);

    patchSystem(SYSTEM, { owner: 1 });
    // The open page reads itself again as soon as the edit lands.
    mockedIpc.getPlanetPage.mockResolvedValueOnce(
      planetPage({ id: WORLD, class: "pc_arctic", anomaly: { ...waiting, found_by: [2] } }),
    );
    usePageStore
      .getState()
      .noteEdit(editResult({ touched_entities: [{ kind: "planet", id: WORLD }] }));
    await vi.advanceTimersByTimeAsync(0);
    expect(draw()).toContain(OWNED);
    expect(draw()).not.toContain(WAITS);
  });

  it("is a plain row on a save too old to survey, and nothing on a scenario", async () => {
    await openWorld({ surveyed_by: 1, surveyors: [1] });
    useFileSessionStore.setState({ capabilities: { ...SAVE_CAPABILITIES, surveys: false } });
    const html = draw();
    expect(html).toMatch(/<span class="k">Surveyed by<\/span>.*Tzynn Empire/);
    expect(html).not.toContain('ins-sec-title">Surveyed by');

    resetStores();
    await open("scenario");
    expect(draw()).not.toContain("Surveyed by");
  });
});
