import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../../api/ipc");
vi.mock("../../../api/events");
vi.mock("../../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../../test/zustandSnapshot"));

import type { MapKnowledge } from "../../../generated/MapKnowledge";
import type { Op } from "../../../generated/Op";
import { SAVE_CAPABILITIES } from "../../../lib/capabilities";
import { t } from "../../../lib/i18n";
import { bindStores } from "../../../store/bindStores";
import { useEntityStore } from "../../../store/entityStore";
import { useFileSessionStore } from "../../../store/fileSessionStore";
import { countryNode, editResult, OPEN_RESULT } from "../../../store/fixture";
import { useGalaxyStore } from "../../../store/galaxyStore";
import { useInspectorStore, type Entry } from "../../../store/inspectorStore";
import { armSession, resetStores } from "../../../store/storeFixture";
import { drawnBy, drawnButton } from "../../../test/drawn";
import { escaped } from "../../../test/elements";
import { mockedIpc } from "../../../test/ipc";
import { openWith } from "../../../test/session";
import { until } from "../../../test/wait";
import { CountryView } from "./CountryView";

bindStores();

const EMPIRE = countryNode();
const PAGE: Entry = { ref: { kind: "country", id: EMPIRE.id }, label: "Test Empire" };
const TITLE = 'aria-label="Map knowledge"';
const SURVEY_ALL = t("entity.knowledge.survey_all");
const REVEAL_ALL = t("entity.knowledge.reveal_all");

const counted = (label: string, count: number) =>
  t("fields.bulk.counted", { label, count: String(count) });

function page(): string {
  useInspectorStore.setState({ stack: [PAGE], tab: "overview" });
  return drawnBy(() => renderToStaticMarkup(<CountryView entry={PAGE} />));
}

/** Lands `known` as the read the page asks for when it opens, and draws the page. */
async function pageWith(known: MapKnowledge): Promise<string> {
  mockedIpc.getMapKnowledge.mockResolvedValueOnce(known);
  useEntityStore.getState().requestKnowledge(EMPIRE.id, null);
  await until(() => expect(useEntityStore.getState().pending.size).toBe(0));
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
  useEntityStore.getState().clear();
  await openWith(OPEN_RESULT, { galaxy: { countries: [EMPIRE] } });
});

describe("an empire's map knowledge", () => {
  it("counts what it knows, between the flags and About", async () => {
    const html = await pageWith(PART);
    expect(html).toContain("20 of 593 known");
    expect(html).toContain("45 of 6,141 surveyed");
    const at = (text: string) => html.indexOf(text);
    expect(at('aria-label="Flags')).toBeLessThan(at(TITLE));
    expect(at(TITLE)).toBeLessThan(at(">About<"));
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

    drawnButton(counted(SURVEY_ALL, 6096)).onClick();
    await until(() => expect(mockedIpc.applyOp).toHaveBeenCalledExactlyOnceWith(op));
    expect(mockedIpc.surveyOp).toHaveBeenCalledExactlyOnceWith(EMPIRE.id, systems, true);

    drawnButton(counted(REVEAL_ALL, 573)).onClick();
    await until(() =>
      expect(mockedIpc.applyOp).toHaveBeenLastCalledWith({
        type: "AddVisitedSystems",
        country: EMPIRE.id,
        systems,
      }),
    );
  });

  it("has nothing left to press once it knows everything", async () => {
    await pageWith({ ...PART, systems_visited: 593, bodies_surveyed: 6141 });
    expect(drawnButton(counted(SURVEY_ALL, 0)).disabled).toBe(true);
    expect(drawnButton(counted(REVEAL_ALL, 0)).disabled).toBe(true);
  });

  it("says how many anomalies a survey of the rest leaves unfound, and nothing at none", async () => {
    const line = (n: number) => escaped(t("entity.knowledge.anomalies_wait", { n }));
    expect(await pageWith({ ...PART, anomalies_waiting: 3 })).toContain(line(3));
    useEntityStore.getState().clear();
    expect(await pageWith(PART)).not.toContain(line(0));
  });

  it("says why it could not be read, until an edit has it read again", async () => {
    mockedIpc.getMapKnowledge.mockRejectedValueOnce(new Error("the country is damaged"));
    useEntityStore.getState().requestKnowledge(EMPIRE.id, null);
    await until(() => expect(useEntityStore.getState().pending.size).toBe(0));
    const said = escaped(t("entity.knowledge.unreadable", { error: "the country is damaged" }));
    expect(page()).toContain(said);

    useEntityStore.getState().noteEdit(editResult({ details_stale: [1] }));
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
