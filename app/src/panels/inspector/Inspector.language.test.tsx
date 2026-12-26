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
import { leaderView, OPEN_RESULT, planetPage } from "../../store/fixture";
import { armGameData, releaseGameData, SUMMARY } from "../../store/gameDataFixture";
import { useGameDataStore } from "../../store/gameDataStore";
import { labelled, useInspectorStore, type EntityRef } from "../../store/inspectorStore";
import { useLanguageStore } from "../../store/languageStore";
import { holdPage, refusePage } from "../../store/pages/pageFixture";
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
