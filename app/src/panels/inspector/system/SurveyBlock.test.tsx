import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../../api/ipc");
vi.mock("../../../api/events");
// Flags come from the map's texture cache, which no test renderer can fill.
vi.mock("../../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../../test/zustandSnapshot"));

import { renderToStaticMarkup } from "react-dom/server";
import type { Op } from "../../../generated/Op";
import { SAVE_CAPABILITIES } from "../../../lib/capabilities";
import { t } from "../../../lib/i18n";
import { bindStores } from "../../../store/bindStores";
import { useEditorStore } from "../../../store/editorStore";
import { useFileSessionStore } from "../../../store/fileSessionStore";
import { countryNode, editResult, name } from "../../../store/fixture";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { drawnBy, drawnButton, drawnField } from "../../../test/drawn";
import { escaped } from "../../../test/elements";
import { mockedIpc } from "../../../test/ipc";
import { ComboField } from "../../ComboField";
import { open, overview, patchSystem, resetStores, SYSTEM } from "../inspectorFixture";
import { SelectionView } from "../selection/SelectionView";

bindStores();

afterEach(() => {
  vi.useRealTimers();
});

beforeEach(() => {
  vi.useFakeTimers();
  vi.clearAllMocks();
  resetStores();
});

const PLAYER = 3;
const EMPIRE = "Terran Federation";
const TITLE = `aria-label="${t("system.surveys.title")}"`;
const SURVEY = t("system.surveys.survey", { empire: EMPIRE });
const UNSURVEY = t("system.surveys.unsurvey", { empire: EMPIRE });
const REVEAL = t("system.surveys.reveal", { empire: EMPIRE });

const country = (id: number, label: string, system_count: number) =>
  countryNode({ id, name: name(label), name_key: label, system_count });

/** Opens a save whose player is the smaller of its two empires. */
async function openSave(): Promise<void> {
  await open("save");
  const { galaxy } = useGalaxyStore.getState();
  const countries = [country(2, "Blorg Commonality", 9), country(PLAYER, EMPIRE, 1)];
  useGalaxyStore.setState({
    galaxy: { ...galaxy!, player_country: PLAYER },
    countries: new Map(countries.map((c) => [c.id, c])),
  });
}

async function press(label: string): Promise<void> {
  drawnButton(label).onClick();
  await vi.advanceTimersByTimeAsync(0);
}

const selected = () => renderToStaticMarkup(<SelectionView />);

describe("surveying and revealing a system", () => {
  it("is offered on its page for the player's empire at first", async () => {
    await openSave();
    const html = drawnBy(overview);
    expect(html).toContain(TITLE);
    const field = drawnField(ComboField, t("entity.country.empire"));
    expect(field.value).toBe(EMPIRE);
    expect(field.items.map((item) => item.label)).toEqual([EMPIRE, "Blorg Commonality"]);
  });

  it("sends the op the core builds of its bodies, and the reveal of the one system", async () => {
    await openSave();
    drawnBy(overview);
    const op: Op = { type: "SetSurveyedBodies", country: PLAYER, bodies: [4, 5], surveyed: true };
    mockedIpc.surveyOp.mockResolvedValue(op);
    mockedIpc.applyOp.mockResolvedValue(editResult());

    await press(SURVEY);
    expect(mockedIpc.surveyOp).toHaveBeenLastCalledWith(PLAYER, [SYSTEM], true);
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith(op);
    await press(UNSURVEY);
    expect(mockedIpc.surveyOp).toHaveBeenLastCalledWith(PLAYER, [SYSTEM], false);
    await press(REVEAL);
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "AddVisitedSystem",
      country: PLAYER,
      system: SYSTEM,
    });
  });

  it("says when the empire picked owns the system", async () => {
    await openSave();
    const owned = escaped(t("system.surveys.owned", { empire: EMPIRE }));
    patchSystem(SYSTEM, { owner: 2 });
    expect(overview()).not.toContain(owned);
    patchSystem(SYSTEM, { owner: PLAYER });
    expect(overview()).toContain(owned);
  });

  it("leaves out what the save is too old for, and all of it on a scenario", async () => {
    await openSave();
    useFileSessionStore.setState({ capabilities: { ...SAVE_CAPABILITIES, surveys: false } });
    const html = overview();
    expect(html).toContain(REVEAL);
    expect(html).not.toContain(SURVEY);

    resetStores();
    await open("scenario");
    expect(overview()).not.toContain(TITLE);
  });
});

describe("surveying and revealing several systems", () => {
  it("sends one edit for them all, and counts those the empire owns", async () => {
    await openSave();
    for (const id of [0, 1, 2]) patchSystem(id, { owner: id === 2 ? null : PLAYER });
    await useEditorStore.getState().setSelection([0, 1, 2], "replace");
    const html = drawnBy(selected);
    expect(html).toContain(TITLE);
    expect(html).toContain(escaped(t("system.surveys.owned_some", { empire: EMPIRE, n: 2 })));

    mockedIpc.surveyOp.mockResolvedValue({
      type: "SetSurveyedBodies",
      country: PLAYER,
      bodies: [4, 5, 6],
      surveyed: true,
    });
    mockedIpc.applyOp.mockResolvedValue(editResult());
    await press(SURVEY);
    expect(mockedIpc.surveyOp).toHaveBeenCalledExactlyOnceWith(PLAYER, [0, 1, 2], true);
    await press(REVEAL);
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "AddVisitedSystems",
      country: PLAYER,
      systems: [0, 1, 2],
    });
  });
});
