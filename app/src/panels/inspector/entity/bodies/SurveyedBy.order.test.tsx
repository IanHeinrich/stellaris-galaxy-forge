import { afterEach, beforeEach, expect, it, vi } from "vitest";

vi.mock("react", async () => (await import("../../../../test/hookHost")).hostedReact("place"));
vi.mock("zustand", () => import("../../../../test/zustandSnapshot"));
// Flags come from the map's texture cache, which no test renderer can fill.
vi.mock("../../../useTextureUrl", () => ({ useTextureUrl: () => undefined }));

import { bindStores } from "../../../../store/bindStores";
import { countryNode, editResult, name, planetPage } from "../../../../store/fixture";
import { useGalaxyStore } from "../../../../store/galaxyStore";
import { useInspectorStore } from "../../../../store/inspectorStore";
import { usePageStore } from "../../../../store/pages/pageStore";
import { hookHost } from "../../../../test/hookHost";
import { mockedIpc } from "../../../../test/ipc";
import { open, resetStores } from "../../inspectorFixture";
import { landPage, render as drawPage, WORLD } from "./bodyPageFixture";

bindStores();

afterEach(() => {
  vi.useRealTimers();
});

const COUNTRIES = ["Terran Federation", "Blorg Commonality", "Tzynn Empire"].map((label, id) =>
  countryNode({ id, name: name(label), name_key: label, system_count: 9 - id }),
);
const [TERRAN, BLORG, TZYNN, GONE] = [0, 1, 2, 40];

/** The world's page with `surveyors` having surveyed it. */
const page = (surveyors: number[]) => planetPage({ id: WORLD, class: "pc_arctic", surveyors });
const fold = (closed: boolean) =>
  useInspectorStore.setState({ sections: { "planet.surveyors": closed } });
/** The empires listed, each after `+ ` where it is ticked. */
const ticks = (html: string) =>
  [
    ...html.matchAll(
      /class="pl-surveyor"><label[^>]*><input type="checkbox"( checked="")?.*?([^>]+)<\/label>/g,
    ),
  ].map(([, checked, empire]) => (checked === undefined ? empire : `+ ${empire}`));

beforeEach(async () => {
  vi.useFakeTimers();
  vi.clearAllMocks();
  resetStores();
  await open("save");
  const { galaxy } = useGalaxyStore.getState();
  useGalaxyStore.setState({
    galaxy: { ...galaxy!, player_country: TERRAN },
    countries: new Map(COUNTRIES.map((c) => [c.id, c])),
  });
});

it("keeps every row where it stood while it is open, one of an empire not listed too", async () => {
  await landPage(page([TZYNN, GONE]));
  fold(false);
  const { render } = hookHost(() => drawPage(WORLD));
  const opened = ["+ Tzynn Empire", "+ #40", "Terran Federation", "Blorg Commonality"];
  expect(ticks(render())).toEqual(opened);

  // The open page reads itself again as soon as an edit lands.
  mockedIpc.getPlanetPage.mockResolvedValueOnce(page([BLORG]));
  usePageStore
    .getState()
    .noteEdit(editResult({ touched_entities: [{ kind: "planet", id: WORLD }] }));
  await vi.advanceTimersByTimeAsync(0);
  expect(ticks(render())).toEqual([
    "Tzynn Empire",
    "#40",
    "Terran Federation",
    "+ Blorg Commonality",
  ]);

  fold(true);
  expect(ticks(render())).toEqual([]);
  fold(false);
  expect(ticks(render())).toEqual([
    "+ Blorg Commonality",
    "Terran Federation",
    "Tzynn Empire",
    "#40",
  ]);
});
