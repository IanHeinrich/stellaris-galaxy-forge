import { afterEach, beforeEach, describe, expect, it, vi, type Mock } from "vitest";

vi.mock("react", async () => (await import("../../test/hookHost")).hostedReact());
vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import { valueOf } from "../../lib/read";
import { hookHost } from "../../test/hookHost";
import { mockedIpc } from "../../test/ipc";
import { until } from "../../test/wait";
import { useDetailsStore } from "../detailsStore";
import { entityAddrOf, planetSummary, systemDetails } from "../fixture";
import { armGameData, releaseGameData, SUMMARY } from "../gameDataFixture";
import { useGameDataStore } from "../gameDataStore";
import { useLanguageStore } from "../app/languageStore";
import { PAGE_KINDS, type AskOf, type PageKind } from "./kinds";
import { usePageStore } from "./pageStore";
import { usePage } from "./usePage";

/** The command each kind reads with, and something a page asks it. */
const ASKED: { [K in PageKind]: [command: unknown, ask: AskOf<K>] } = {
  view: [mockedIpc.getEntity, { addr: entityAddrOf("fleet"), path: [] }],
  source: [mockedIpc.getEntitySource, entityAddrOf("fleet")],
  schema: [mockedIpc.getEntitySchema, "fleet"],
  planet: [mockedIpc.getPlanetPage, 3],
  unlisted: [mockedIpc.getUnlistedBody, { id: 4, system: 0 }],
  stored: [mockedIpc.getStoredResources, 1],
  leaders: [mockedIpc.getLeaders, 1],
  government: [mockedIpc.getGovernment, 1],
  research: [mockedIpc.getResearch, 1],
  relics: [mockedIpc.getRelics, 1],
  diplomacy: [mockedIpc.getDiplomacy, 1],
  powers: [mockedIpc.getPowers, null],
  standings: [mockedIpc.getStandings, null],
  warInHeaven: [mockedIpc.getWarInHeaven, null],
  war: [mockedIpc.getWar, 1],
  federation: [mockedIpc.getFederation, 1],
  species: [mockedIpc.getSpecies, 5],
  empireSpecies: [mockedIpc.getEmpireSpecies, 1],
  knowledge: [mockedIpc.getMapKnowledge, { country: 1, systems: null }],
  scripts: [mockedIpc.getSystemScripts, 1],
  definition: [mockedIpc.getInitializerDefinition, "basic_init_01"],
  classRolls: [mockedIpc.getClassRolls, { system: 1, body: 3, className: "pc_desert" }],
};
const KINDS = Object.keys(ASKED) as PageKind[];
const FOLLOWS_LANGUAGE = KINDS.filter((kind) => PAGE_KINDS[kind].gameData);

/** The language the core answers in, which is the one it last loaded. */
let answering = "english";

const commandOf = (kind: PageKind) => ASKED[kind][0] as Mock<() => Promise<unknown>>;
const readsOf = (kind: PageKind) => commandOf(kind).mock.calls.length;
const counts = (of: (kind: PageKind) => unknown) =>
  Object.fromEntries(KINDS.map((kind) => [kind, of(kind)]));

beforeEach(() => {
  armGameData();
  answering = "english";
  mockedIpc.stellarisLanguage.mockResolvedValue(null);
  mockedIpc.loadGameData.mockImplementation(async (_install, _userDir, language) => {
    answering = language ?? "english";
    return { ...SUMMARY, language: answering };
  });
  for (const kind of KINDS) {
    commandOf(kind).mockReset();
    commandOf(kind).mockImplementation(async () => ({ [answering]: true }));
  }
});
afterEach(() => {
  useLanguageStore.getState().choose(null);
  releaseGameData();
});

describe("a change of language with pages open", () => {
  it("reads what the game data words once more in the new one, and the rest not at all", async () => {
    await useGameDataStore.getState().load();
    usePageStore.getState().clear();
    const hosts = KINDS.map((kind) => {
      const ask = ASKED[kind][1];
      return [kind, hookHost(() => valueOf(usePage(kind, ask as never)))] as const;
    });
    const shown = (): Record<string, unknown> =>
      Object.fromEntries(hosts.map(([kind, host]) => [kind, host.render()]));
    const saying = (language: string) => expect.objectContaining({ [language]: true }) as unknown;

    shown();
    await until(() => expect(shown()).toEqual(counts(() => saying("english"))));
    expect(counts(readsOf)).toEqual(counts(() => 1));

    // The pages are drawn again at each step of the load, as they are in the app.
    const blank: string[] = [];
    const stop = useGameDataStore.subscribe(() => {
      for (const [kind, value] of Object.entries(shown())) if (value === null) blank.push(kind);
    });
    await useGameDataStore.getState().chooseLanguage("german");
    const follows = (kind: PageKind) => FOLLOWS_LANGUAGE.includes(kind);
    await until(() =>
      expect(shown()).toEqual(counts((kind) => saying(follows(kind) ? "german" : "english"))),
    );
    stop();

    expect(counts(readsOf)).toEqual(counts((kind) => (follows(kind) ? 2 : 1)));
    expect(blank).toEqual([]);
  });

  it("keeps the open system's details while they are read once more", async () => {
    mockedIpc.getSystemDetails.mockReset();
    mockedIpc.getSystemDetails.mockImplementation(async (ids) =>
      ids.map((id) => systemDetails({ id, planets: [planetSummary({ name_key: answering })] })),
    );
    await useGameDataStore.getState().load();
    useDetailsStore.getState().clear();
    const named = () => useDetailsStore.getState().details.get(1)?.planets[0].name_key;
    // What the system's page does whenever its version moves.
    const ask = () => useDetailsStore.getState().request([1]);
    ask();
    await until(() => expect(named()).toBe("english"));

    const seen: unknown[] = [];
    const stop = useDetailsStore.subscribe((state, previous) => {
      seen.push(named());
      if (state.version !== previous.version) ask();
    });
    await useGameDataStore.getState().chooseLanguage("german");
    await until(() => expect(named()).toBe("german"));
    stop();
    expect(new Set(seen)).toEqual(new Set(["english", "german"]));
    expect(mockedIpc.getSystemDetails).toHaveBeenCalledTimes(2);
  });
});
