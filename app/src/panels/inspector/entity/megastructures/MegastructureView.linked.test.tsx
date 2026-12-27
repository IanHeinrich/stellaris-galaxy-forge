import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, beforeEach, expect, it, vi } from "vitest";

vi.mock("react", async () => (await import("../../../../test/hookHost")).hostedReact("place"));
vi.mock("zustand", () => import("../../../../test/zustandSnapshot"));
vi.mock("../../../useTextureUrl", () => ({ useTextureUrl: () => undefined }));

import { DETAILS_DEBOUNCE_MS } from "../../../../store/batching";
import { bindStores } from "../../../../store/bindStores";
import { entityView, fact, megastructureSummary } from "../../../../store/fixture";
import { useGalaxyStore } from "../../../../store/galaxyStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { megastructureEntry, useInspectorStore } from "../../../../store/inspectorStore";
import { holdPage } from "../../../../store/pages/pageFixture";
import { countryNode, inRows, megastructureTypeView, name } from "../../../../test/builders";
import { drawnBy, drawnField } from "../../../../test/drawn";
import { hookHost } from "../../../../test/hookHost";
import { mockedIpc } from "../../../../test/ipc";
import { PickerField } from "../../../EditField";
import { details, open, planet, resetStores, SYSTEM } from "../../inspectorFixture";
import { MegastructureView } from "./MegastructureView";

bindStores();

const [ARRAY, OWNER, KEPLER] = [7, 16, 4];
const NAMES = {
  spy_orb_0: "Sentry Array Construction Site",
  spy_orb_1: "Sentry Array I",
  spy_orb_2: "Sentry Array",
};
const STAGES = Object.keys(NAMES);

afterEach(() => {
  vi.useRealTimers();
});

beforeEach(async () => {
  vi.useFakeTimers();
  vi.clearAllMocks();
  resetStores();
  await open("save");
  const owner = countryNode({ id: OWNER, name: name("Ti Zru"), name_key: "Ti Zru" });
  useGalaxyStore.setState({ countries: new Map([[OWNER, owner]]) });
  const types = STAGES.map((key, i) =>
    megastructureTypeView(key, { upgrade_from: i === 0 ? [] : [STAGES[i - 1]] }),
  );
  useGameDataStore.setState({
    names: new Map(Object.entries(NAMES)),
    megastructureTypes: inRows(new Map(types.map((type) => [type.key, type])), [
      [["build", ...STAGES]],
    ]),
  });
  mockedIpc.getMegastructureTypeChoices.mockResolvedValue(STAGES);
  mockedIpc.getSystemDetails.mockResolvedValue([
    details({
      planets: [planet(KEPLER, "Kepler")],
      megastructures: [megastructureSummary({ id: ARRAY, kind: "spy_orb_1", planet: KEPLER })],
    }),
  ]);
});

it("leaves its planet's place empty until the planet has a name", async () => {
  const addr = { kind: "megastructure" as const, id: ARRAY };
  const orbited = { ...fact("Planet", String(KEPLER)), path: ["planet"] };
  const placed = { ...fact("System", String(SYSTEM)), path: ["coordinate", "origin"] };
  const view = entityView("megastructure", {
    addr,
    overview: [
      { ...orbited, link: { kind: "planet", id: KEPLER } },
      { ...placed, link: { kind: "system", id: SYSTEM } },
    ],
  });
  holdPage("view", { addr, path: view.path }, view);
  const format = {
    key: "PLANET_NAME_FORMAT",
    literal: false,
    variables: [
      { name: "PARENT", value: name("Ossa") },
      { name: "NUMERAL", value: name("II") },
    ],
  };
  mockedIpc.getSystemDetails.mockResolvedValue([
    details({
      planets: [planet(KEPLER, "", { name: format, name_key: format.key })],
      megastructures: [megastructureSummary({ id: ARRAY, kind: "spy_orb_1", planet: KEPLER })],
    }),
  ]);
  let answer: (texts: string[]) => void = () => undefined;
  mockedIpc.resolveNames.mockImplementation(() => new Promise((done) => (answer = done)));
  useGameDataStore.setState({
    status: "ready",
    names: new Map([["PLANET_NAME_FORMAT", "$PARENT$ $NUMERAL$"]]),
  });
  const entry = megastructureEntry(ARRAY, "Sentry Array");
  const root = { ref: { kind: "system" as const, id: SYSTEM }, label: "Alpha Centauri" };
  useInspectorStore.setState({ stack: [root, entry], tab: "overview" });
  const { render } = hookHost(() => renderToStaticMarkup(<MegastructureView entry={entry} />));
  const planetRow = /<span class="k">Planet<\/span><span>(.*?)<\/span>/;
  const orbits = () => planetRow.exec(render().replace(/ title="[^"]*"/g, ""))?.[1];
  expect(orbits()).toBe("");
  await vi.advanceTimersByTimeAsync(DETAILS_DEBOUNCE_MS);
  expect(orbits()).toBe("");
  await vi.advanceTimersByTimeAsync(0);
  answer(["Ossa II"]);
  await vi.advanceTimersByTimeAsync(0);
  expect(orbits()).toContain("Ossa II");
});

it("names what its ids stand for and has its Type field on a page opened by a link", async () => {
  const addr = { kind: "megastructure" as const, id: ARRAY };
  const row = (label: string, value: string, path: string[]) => ({ ...fact(label, value), path });
  const view = entityView("megastructure", {
    addr,
    overview: [
      row("Type", "spy_orb_1", ["type"]),
      { ...row("Owner", `#${OWNER}`, ["owner"]), link: { kind: "country", id: OWNER } },
      { ...row("Planet", `#${KEPLER}`, ["planet"]), link: { kind: "planet", id: KEPLER } },
      {
        ...row("System", `#${SYSTEM}`, ["coordinate", "origin"]),
        link: { kind: "system", id: SYSTEM },
      },
    ],
  });
  holdPage("view", { addr, path: view.path }, view);
  const entry = megastructureEntry(ARRAY, "Sentry Array");
  useInspectorStore.setState({ stack: [entry], tab: "overview" });
  // Nothing has read the system, as when an empire's or a leader's page leads here.
  const { render } = hookHost(() => renderToStaticMarkup(<MegastructureView entry={entry} />));
  expect(render()).toContain("Sentry Array I");
  for (let i = 0; i < 4; i++) {
    render();
    await vi.advanceTimersByTimeAsync(DETAILS_DEBOUNCE_MS);
  }
  const html = drawnBy(render);
  for (const text of ["Ti Zru", "Kepler", "Alpha Centauri"]) expect(html).toContain(text);
  for (const id of [OWNER, KEPLER, SYSTEM]) expect(html).not.toContain(`>#${id}`);

  const { items, current } = drawnField(PickerField, "Type");
  expect(items.map((item) => item.label)).toEqual([
    "Stage 1 of 3: Construction Site",
    "Stage 2 of 3: I",
    "Stage 3 of 3: Finished",
  ]);
  expect(items.map((item) => item.group)).toEqual([undefined, undefined, undefined]);
  expect(current.fullLabel).toBe("Sentry Array — Stage 2 of 3: I");
});
