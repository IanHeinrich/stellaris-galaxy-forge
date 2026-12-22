import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../../api/ipc");
vi.mock("../../../api/events");
// Flags come from the map's texture cache, which no test renderer can fill.
vi.mock("../../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../../test/zustandSnapshot"));

import { renderToStaticMarkup } from "react-dom/server";
import type { MapKnowledge } from "../../../generated/MapKnowledge";
import type { Op } from "../../../generated/Op";
import { SAVE_CAPABILITIES } from "../../../lib/capabilities";
import { t } from "../../../lib/i18n";
import { bindStores } from "../../../store/bindStores";
import { useEditorStore } from "../../../store/editorStore";
import { useEntityStore } from "../../../store/entityStore";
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
const SURVEY = t("system.surveys.survey");
const UNSURVEY = t("system.surveys.unsurvey");
const REVEAL = t("system.surveys.reveal");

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

const counted = (label: string, count: number) =>
  t("fields.bulk.counted", { label, count: String(count) });

/** Three systems of ten bodies, one visited, with four bodies surveyed. */
const PART: MapKnowledge = {
  systems_visited: 1,
  systems: 3,
  bodies_surveyed: 4,
  bodies: 10,
  anomalies_waiting: 0,
};

/** Lands `known` as the read the block asks for when it is shown for the player. */
async function count(systems: number[], known: MapKnowledge): Promise<void> {
  mockedIpc.getMapKnowledge.mockResolvedValueOnce(known);
  useEntityStore.getState().requestKnowledge(PLAYER, systems);
  await vi.advanceTimersByTimeAsync(0);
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
    await count([SYSTEM], { ...PART, systems_visited: 0, systems: 1 });
    drawnBy(overview);
    const op: Op = { type: "SetSurveyedBodies", country: PLAYER, bodies: [4, 5], surveyed: true };
    mockedIpc.surveyOp.mockResolvedValue(op);
    mockedIpc.applyOp.mockResolvedValue(editResult());

    await press(counted(SURVEY, 6));
    expect(mockedIpc.surveyOp).toHaveBeenLastCalledWith(PLAYER, [SYSTEM], true);
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith(op);
    await press(counted(UNSURVEY, 4));
    expect(mockedIpc.surveyOp).toHaveBeenLastCalledWith(PLAYER, [SYSTEM], false);
    await press(counted(REVEAL, 1));
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "AddVisitedSystem",
      country: PLAYER,
      system: SYSTEM,
    });
  });

  it("counts again after an edit, its undo and its redo, and is off where nothing is left", async () => {
    await openSave();
    const none = { ...PART, systems: 1, bodies_surveyed: 0 };
    const all = { ...PART, systems: 1, bodies_surveyed: 10 };
    await count([SYSTEM], none);
    drawnBy(overview);
    expect(drawnButton(counted(UNSURVEY, 0)).disabled).toBe(true);
    expect(drawnButton(counted(REVEAL, 0)).disabled).toBe(true);

    const touched = editResult({ touched_entities: [{ kind: "country", id: PLAYER }] });
    mockedIpc.surveyOp.mockResolvedValue({
      type: "SetSurveyedBodies",
      country: PLAYER,
      bodies: [4, 5],
      surveyed: true,
    });
    mockedIpc.applyOp.mockResolvedValue(touched);
    mockedIpc.undo.mockResolvedValue(touched);
    mockedIpc.redo.mockResolvedValue(touched);
    const { undo, redo } = useEditorStore.getState();
    for (const [step, left, read] of [
      [() => press(counted(SURVEY, 10)), 0, all],
      [undo, 10, none],
      [redo, 0, all],
    ] as const) {
      await step();
      await count([SYSTEM], read);
      drawnBy(overview);
      expect(drawnButton(counted(SURVEY, left)).disabled).toBe(left === 0);
    }
    expect(mockedIpc.getMapKnowledge).toHaveBeenCalledTimes(4);
  });

  it("offers nothing to press until the systems shown are counted, or when they can't be", async () => {
    await openSave();
    await count([SYSTEM + 1], PART);
    drawnBy(overview);
    for (const label of [SURVEY, UNSURVEY, REVEAL]) {
      expect(drawnButton(label).disabled).toBe(true);
    }

    mockedIpc.getMapKnowledge.mockRejectedValueOnce(new Error("no such system"));
    useEntityStore.getState().requestKnowledge(PLAYER, [SYSTEM]);
    await vi.advanceTimersByTimeAsync(0);
    const said = t("entity.knowledge.unreadable", { error: "no such system" });
    expect(drawnBy(overview)).toContain(escaped(said));
    expect(drawnButton(SURVEY).disabled).toBe(true);
  });

  it("says how many anomalies a survey leaves unfound, and nothing at none", async () => {
    await openSave();
    const line = (n: number) => escaped(t("entity.knowledge.anomalies_wait", { n }));
    await count([SYSTEM], { ...PART, anomalies_waiting: 1 });
    expect(overview()).toContain(line(1));
    useEntityStore.getState().clear();
    await count([SYSTEM], PART);
    expect(overview()).not.toContain(line(0));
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
    expect(html).toContain(`>${REVEAL}<`);
    expect(html).not.toContain(`>${SURVEY}<`);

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
    await count([0, 1, 2], PART);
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
    await press(counted(SURVEY, 6));
    expect(mockedIpc.surveyOp).toHaveBeenCalledExactlyOnceWith(PLAYER, [0, 1, 2], true);
    await press(counted(REVEAL, 2));
    expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
      type: "AddVisitedSystems",
      country: PLAYER,
      systems: [0, 1, 2],
    });
  });
});
