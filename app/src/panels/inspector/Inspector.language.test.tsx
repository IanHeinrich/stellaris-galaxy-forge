import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../useTextureUrl", () => ({
  useTextureUrl: () => undefined,
  useTextureFailed: () => false,
}));
vi.mock("zustand", () => import("../../test/zustandSnapshot"));
// Every line of the other language is marked, so one still in English shows whatever is translated.
vi.mock("../../lib/i18n/catalogue", async (original) => {
  const real = await original<typeof import("../../lib/i18n/catalogue")>();
  const { ENGLISH } = await import("../../lib/i18n/english");
  const marked = (message: Message): Message =>
    typeof message === "string"
      ? `«${message}»`
      : (Object.fromEntries(
          Object.entries(message).map(([rule, text]) => [rule, `«${text}»`]),
        ) as Message);
  const lines = Object.entries(ENGLISH).map(([key, text]) => [key, marked(text)] as const);
  return { ...real, loadCatalogue: async (tag: string) => (tag === "en" ? null : new Map(lines)) };
});

import type { Message } from "../../lib/i18n/format";
import { msg } from "../../lib/i18n";
import { bindStores } from "../../store/bindStores";
import {
  detailOf,
  leaderView,
  OPEN_RESULT,
  planetPage,
  SCENARIO_RESULT,
  SYSTEM_SCRIPTS,
} from "../../store/fixture";
import { useDetailsStore } from "../../store/detailsStore";
import { useEditorStore } from "../../store/editorStore";
import { armGameData, releaseGameData, RIHINAR, SUMMARY } from "../../store/gameDataFixture";
import { useGameDataStore } from "../../store/gameDataStore";
import {
  labelled,
  useInspectorStore,
  type EntityRef,
  type Entry,
  type InspectorTab,
} from "../../store/inspectorStore";
import { useLanguageStore } from "../../store/app/languageStore";
import { holdPage, refusePage } from "../../store/pages/pageFixture";
import { megastructureSummary } from "../../test/builders";
import { flush } from "../../test/flush";
import { mockedIpc } from "../../test/ipc";
import { inSystem, openWith } from "../../test/session";
import { until } from "../../test/wait";
import { Inspector } from "./Inspector";
import { details, planet, SYSTEM } from "./inspectorFixture";

bindStores();

const EMPIRE = 1;
const WORLD = 141;

beforeEach(() => {
  armGameData();
  mockedIpc.stellarisLanguage.mockResolvedValue(null);
  mockedIpc.loadGameData.mockImplementation(async (_install, _userDir, language) => ({
    ...SUMMARY,
    language: language ?? "english",
  }));
});
afterEach(async () => {
  useLanguageStore.getState().choose(null);
  await until(() => expect(useLanguageStore.getState().text).toBe("en"));
  releaseGameData();
});

/** The words the inspector shows, its tooltips included, that no message wrote in the language shown. */
function unmarked(): string[] {
  const html = renderToStaticMarkup(<Inspector />);
  const texts = [...html.matchAll(/>([^<>]+)<|(?:title|aria-label)="([^"]+)"/g)].map(
    ([, text, attribute]) => (text ?? attribute).trim(),
  );
  return [...new Set(texts)].filter((text) => /\p{L}{3}/u.test(text) && !text.includes("«"));
}

/** System `SYSTEM`'s own page on `tab`, in a scenario its scripts reach. */
async function openSystemPage(tab: InspectorTab): Promise<void> {
  mockedIpc.getSystem.mockImplementation(async (id) => detailOf(id));
  await openWith(SCENARIO_RESULT);
  await useEditorStore.getState().select(SYSTEM);
  await until(() => expect(useEditorStore.getState().inspected?.system.id).toBe(SYSTEM));
  holdPage("scripts", SYSTEM, SYSTEM_SCRIPTS);
  useInspectorStore.setState({
    stack: [{ ref: { kind: "system", id: SYSTEM }, label: "Sol" }],
    tab,
  });
}

function openPage(ref: EntityRef, label: ReturnType<typeof labelled>): void {
  const system = { ref: { kind: "system", id: SYSTEM } as const, label: "Sol" };
  useInspectorStore.setState({ stack: [system, { ref, ...label }], tab: "overview" });
}

const PLANET: EntityRef = { kind: "body", system: SYSTEM, id: WORLD };
const FLEET: EntityRef = { kind: "fleet", id: 5 };

const PAGES: [page: string, open: () => void, names: string[]][] = [
  [
    "a leader's page",
    () => {
      holdPage("leaders", EMPIRE, [leaderView({ id: 9 })]);
      openPage({ kind: "leader", country: EMPIRE, id: 9 }, labelled("Haghonon"));
    },
    ["Sol", "Haghonon"],
  ],
  [
    "a planet's page",
    () => {
      const page = planetPage({ id: WORLD, system: SYSTEM });
      inSystem(details({ planets: [planet(WORLD, page.name_key)] }));
      holdPage("planet", WORLD, page);
      openPage(PLANET, labelled("Planet"));
    },
    ["Sol", "Planet"],
  ],
  [
    "the page of a planet that couldn't be read",
    () => {
      refusePage("planet", WORLD, "disk full");
      openPage(PLANET, labelled("Sol IV"));
    },
    ["Sol", "Sol IV"],
  ],
  [
    "a page opened under a message",
    () => openPage(FLEET, labelled(msg("inspector.crumbs.n_selected", { n: 2 }))),
    ["Sol"],
  ],
];

describe("after a change of language", () => {
  it.each(PAGES)("%s keeps only the names in it", async (_, open, names) => {
    await useGameDataStore.getState().load();
    await openWith(OPEN_RESULT);
    open();
    expect(unmarked().length).toBeGreaterThan(names.length);

    await useGameDataStore.getState().chooseLanguage("german");
    await until(() => expect(useLanguageStore.getState().text).toBe("de"));
    expect(unmarked()).toEqual(names);
  });
});

describe("while game data is read again", () => {
  const SWARM = "dyson_swarm_2";
  const MEGASTRUCTURE = 16;
  const worded = (key: string) => `${key.replace(/[%$_]/g, " ").trim()} in words`;

  it.each<[string, Entry]>([
    [
      "megastructure",
      { ref: { kind: "megastructure", id: MEGASTRUCTURE }, label: "Dyson Swarm (stage 1)" },
    ],
    ["planet", { ref: PLANET, label: "Planet" }],
    ["leader", { ref: { kind: "leader", country: EMPIRE, id: 9 }, label: "Haghonon" }],
  ])("a %s's page keeps every name it shows until the new ones are here", async (_, page) => {
    const { name } = RIHINAR;
    mockedIpc.getNames.mockImplementation(async (keys) =>
      Object.fromEntries(keys.map((key) => [key, worded(key)])),
    );
    mockedIpc.resolveNames.mockImplementation(async (names) => names.map((n) => worded(n.key)));
    await useGameDataStore.getState().load();
    await openWith(OPEN_RESULT);
    const world = planetPage({ id: WORLD, system: SYSTEM, name });
    inSystem(
      details({
        planets: [{ ...planet(WORLD, world.name_key), name }],
        megastructures: [megastructureSummary({ id: MEGASTRUCTURE, kind: SWARM })],
      }),
    );
    mockedIpc.getSystemDetails.mockResolvedValue([...useDetailsStore.getState().details.values()]);
    const leaders = [leaderView({ id: 9, name })];
    mockedIpc.getPlanetPage.mockResolvedValue(world);
    mockedIpc.getLeaders.mockResolvedValue(leaders);
    holdPage("planet", WORLD, world);
    holdPage("leaders", EMPIRE, leaders);
    openPage(page.ref, labelled(page.label));
    const drawn = () => renderToStaticMarkup(<Inspector />);
    drawn();
    await useGameDataStore.getState().fetchNames([SWARM, world.class]);
    await until(() => expect(drawn()).toContain(" in words"));
    await flush();
    const before = drawn();

    const seen = new Set<string>();
    const stop = useGameDataStore.subscribe(() => seen.add(drawn()));
    await useGameDataStore.getState().load();
    await flush();
    stop();
    expect([...seen]).toEqual([before]);
  });
});

describe("while game data is read in another language", () => {
  it.each<[InspectorTab, string]>([
    ["scripts", 'class="ins-tab on">Scripts<'],
    ["overview", ">Change…<"],
  ])("a scenario system's page stays on its %s tab as it was", async (tab, shows) => {
    await useGameDataStore.getState().load();
    await openSystemPage(tab);
    const drawn = () => renderToStaticMarkup(<Inspector />);
    expect(drawn()).toContain(shows);

    const seen: [status: string, tab: InspectorTab, shown: boolean][] = [];
    const stop = useGameDataStore.subscribe(({ status }) => {
      // Going to another system and back checks the tab against those a system offers now.
      const { stack, setRoot } = useInspectorStore.getState();
      const [here] = stack;
      setRoot({ ref: { kind: "system", id: SYSTEM + 1 }, label: "Barnard's Star" });
      setRoot(here);
      seen.push([status, useInspectorStore.getState().tab, drawn().includes(shows)]);
    });
    await useGameDataStore.getState().load();
    stop();
    expect(seen.map(([status]) => status)).toContain("loading");
    expect(new Set(seen.map(([, on, shown]) => `${on} ${shown}`))).toEqual(
      new Set([`${tab} true`]),
    );
  });
});
