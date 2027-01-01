import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../../../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../../../../test/zustandSnapshot"));

import type { MapKnowledge } from "../../../../../generated/MapKnowledge";
import type { Op } from "../../../../../generated/Op";
import { SAVE_CAPABILITIES } from "../../../../../lib/capabilities";
import { t } from "../../../../../lib/i18n";
import { bindStores } from "../../../../../store/bindStores";
import { pagesSettled } from "../../../../../store/pages/pageFixture";
import { usePageStore } from "../../../../../store/pages/pageStore";
import { useFileSessionStore } from "../../../../../store/fileSessionStore";
import { countryNode, editResult, OPEN_RESULT } from "../../../../../store/fixture";
import { useGalaxyStore } from "../../../../../store/galaxyStore";
import { useInspectorStore, type Entry } from "../../../../../store/inspectorStore";
import { armSession, resetStores } from "../../../../../store/storeFixture";
import { drawnBy, drawnButton } from "../../../../../test/drawn";
import { escaped, shown } from "../../../../../test/elements";
import { flush } from "../../../../../test/flush";
import { mockedIpc } from "../../../../../test/ipc";
import { askedButtons, askedTexts, goOn, questions } from "../../../../../test/questions";
import { openWith } from "../../../../../test/session";
import { until } from "../../../../../test/wait";
import { CountryView } from "../CountryView";

bindStores();

const EMPIRE = countryNode();
const PAGE: Entry = { ref: { kind: "country", id: EMPIRE.id }, label: "Test Empire" };
const SURVEY_ALL = t("entity.knowledge.survey_all");
const REVEAL_ALL = t("entity.knowledge.reveal_all");

function page(): string {
  useInspectorStore.setState({ stack: [PAGE], tab: "overview" });
  return drawnBy(() => renderToStaticMarkup(<CountryView entry={PAGE} />));
}

/** Lands `known` as the read the page asks for when it opens, and draws the page. */
async function pageWith(known: MapKnowledge): Promise<string> {
  mockedIpc.getMapKnowledge.mockResolvedValueOnce(known);
  usePageStore.getState().request("knowledge", { country: EMPIRE.id, systems: null });
  await pagesSettled();
  return page();
}

const PART = {
  systems_visited: 20,
  systems: 593,
  bodies_surveyed: 45,
  bodies: 6141,
  anomalies_waiting: 0,
};

beforeEach(async () => {
  vi.clearAllMocks();
  resetStores();
  armSession();
  usePageStore.getState().clear();
  await openWith(OPEN_RESULT, { galaxy: { countries: [EMPIRE] } });
});

describe("an empire's map knowledge", () => {
  it("counts what it knows on a card of the empire's page, above the flags", async () => {
    expect(shown(await pageWith(PART))).toContain(
      `Map knowledge Systems 20 of 593 known ${REVEAL_ALL} Bodies 45 of 6,141 surveyed ${SURVEY_ALL}`,
    );
    expect(shown(page())).toMatch(/select them on the map\. Script flags/);
  });

  it("surveys and reveals the whole galaxy in one edit each", async () => {
    await pageWith(PART);
    const systems = [...useGalaxyStore.getState().systems.keys()];
    const op: Op = {
      type: "SetSurveyedBodies",
      country: EMPIRE.id,
      bodies: [1, 2],
      surveyed: true,
    };
    mockedIpc.surveyOp.mockResolvedValue(op);
    mockedIpc.applyOp.mockResolvedValue(editResult());

    drawnButton(SURVEY_ALL).onClick();
    await until(() => expect(mockedIpc.applyOp).toHaveBeenCalledExactlyOnceWith(op));
    expect(mockedIpc.surveyOp).toHaveBeenCalledExactlyOnceWith(EMPIRE.id, systems, true);

    drawnButton(REVEAL_ALL).onClick();
    await until(() =>
      expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
        type: "AddVisitedSystems",
        country: EMPIRE.id,
        systems,
      }),
    );
  });

  it("offers no button for what it knows all of", async () => {
    const html = await pageWith({ ...PART, systems_visited: 593 });
    expect(html).not.toContain(REVEAL_ALL);
    expect(html).toContain(SURVEY_ALL);
    usePageStore.getState().clear();
    expect(await pageWith({ ...PART, bodies_surveyed: 6141 })).not.toContain(SURVEY_ALL);
  });

  it("says how to change only some systems, even once all are known", async () => {
    const line = t("entity.knowledge.some_systems");
    const all = { ...PART, systems_visited: 593, bodies_surveyed: 6141 };
    expect(await pageWith(all)).toContain(line);
    useFileSessionStore.setState({
      capabilities: { ...SAVE_CAPABILITIES, surveys: false, reveal_systems: false },
    });
    expect(page()).not.toContain(line);
  });

  it("asks before a survey that leaves anomalies unfound, and only then", async () => {
    mockedIpc.surveyOp.mockResolvedValue({
      type: "SetSurveyedBodies",
      country: EMPIRE.id,
      bodies: [1],
      surveyed: true,
    });
    mockedIpc.applyOp.mockResolvedValue(editResult());
    const line = t("entity.knowledge.anomalies_wait", { n: 3 });
    expect(await pageWith({ ...PART, anomalies_waiting: 3 })).not.toContain(escaped(line));

    questions.mockReturnValueOnce(null);
    drawnButton(SURVEY_ALL).onClick();
    await until(() => expect(askedTexts()).toEqual([expect.stringContaining(line)]));
    await flush();
    expect(mockedIpc.applyOp).not.toHaveBeenCalled();

    questions.mockImplementationOnce(goOn);
    drawnButton(SURVEY_ALL).onClick();
    await until(() => expect(mockedIpc.applyOp).toHaveBeenCalledOnce());
    expect(askedButtons()).toEqual([[SURVEY_ALL], [SURVEY_ALL]]);
  });

  it("says why it could not be read, until an edit has it read again", async () => {
    mockedIpc.getMapKnowledge.mockRejectedValueOnce(new Error("the country is damaged"));
    usePageStore.getState().request("knowledge", { country: EMPIRE.id, systems: null });
    await pagesSettled();
    const said = escaped(t("entity.knowledge.unreadable", { error: "the country is damaged" }));
    expect(page()).toContain(said);
    mockedIpc.getMapKnowledge.mockRejectedValueOnce(new Error("still damaged"));
    drawnButton("Try again").onClick();
    await pagesSettled();
    expect(mockedIpc.getMapKnowledge).toHaveBeenCalledTimes(2);

    usePageStore.getState().noteEdit(editResult({ details_stale: [1] }));
    const html = await pageWith(PART);
    expect(html).not.toContain(said);
    expect(html).toContain("20 of 593");
  });

  it("leaves the surveys out of a save too old for them", async () => {
    useFileSessionStore.setState({ capabilities: { ...SAVE_CAPABILITIES, surveys: false } });
    const html = await pageWith({ ...PART, anomalies_waiting: 3 });
    expect(html).toContain("20 of 593");
    expect(html).not.toContain(SURVEY_ALL);
    expect(html).not.toContain("6,141");
    expect(html).not.toContain(escaped(t("entity.knowledge.anomalies_wait", { n: 3 })));
  });
});
