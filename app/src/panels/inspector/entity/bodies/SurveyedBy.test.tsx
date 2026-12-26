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
import { drawnBy, drawnButton, drawnField } from "../../../../test/drawn";
import { escaped } from "../../../../test/elements";
import { mockedIpc } from "../../../../test/ipc";
import { ComboField } from "../../../ComboField";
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
const picker = () => drawnField(ComboField, t("entity.surveys.add"));
const removal = (empire: string) => t("entity.surveys.remove_label", { name: empire });

beforeEach(() => {
  vi.useFakeTimers();
  vi.clearAllMocks();
  resetStores();
});

describe("Surveyed by on a save body's page", () => {
  it("lists each empire with its remove button and offers the others, the player's first", async () => {
    const html = await openWorld({ surveyed_by: 1, surveyors: [1] });
    expect(html).toContain('aria-label="Surveyed by"');
    expect(html).toContain(">Tzynn Empire ›</button>");
    expect(picker().items.map((item) => item.label)).toEqual([
      "Terran Federation",
      "Blorg Commonality",
    ]);

    mockedIpc.applyOp.mockResolvedValue(editResult());
    drawnButton(removal("Tzynn Empire")).onClick();
    await vi.advanceTimersByTimeAsync(0);
    expect(mockedIpc.applyOp).toHaveBeenCalledExactlyOnceWith({
      type: "SetSurveyed",
      country: 1,
      body: WORLD,
      surveyed: false,
    });
  });

  it("shows the empire a pick adds, though the edit names only that empire, and drops it on undo", async () => {
    await openWorld({ surveyed_by: 1, surveyors: [1] });
    const page = lastAnswer(usePageStore.getState().held, "planet", WORLD)!;
    const touched = editResult({ touched_entities: [{ kind: "country", id: PLAYER }] });
    // The open page reads itself again as soon as the edit lands.
    const answers = (surveyors: number[]) =>
      mockedIpc.getPlanetPage.mockResolvedValueOnce({ ...page, surveyors });

    mockedIpc.applyOp.mockResolvedValue(touched);
    answers([PLAYER, 1]);
    picker().onPick(String(PLAYER));
    await vi.advanceTimersByTimeAsync(0);
    expect(mockedIpc.applyOp).toHaveBeenCalledExactlyOnceWith({
      type: "SetSurveyed",
      country: PLAYER,
      body: WORLD,
      surveyed: true,
    });
    expect(draw()).toContain(removal("Terran Federation"));

    mockedIpc.undo.mockResolvedValue(touched);
    answers([1]);
    await useEditorStore.getState().undo();
    await vi.advanceTimersByTimeAsync(0);
    expect(draw()).not.toContain(removal("Terran Federation"));
  });

  it("says an owned system counts as surveyed, and that adding finds no waiting anomaly", async () => {
    const waiting = { category: "burning_world_cat", found_by: [] };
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
    expect(html).not.toContain('aria-label="Surveyed by"');

    resetStores();
    await open("scenario");
    expect(draw()).not.toContain("Surveyed by");
  });
});
