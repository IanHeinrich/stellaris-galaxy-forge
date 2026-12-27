import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { NULL_ID } from "../../generated/constants";
import {
  countryNode,
  megastructureSummary,
  OPEN_RESULT,
  planetPage,
  planetSummary,
  systemDetails,
} from "../../store/fixture";

vi.mock("../useTextureUrl", () => ({
  useTextureUrl: () => undefined,
  useTextureFailed: () => false,
}));
vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import { bindStores } from "../../store/bindStores";
import { holdPage, readPage } from "../../store/pages/pageFixture";
import { useGameDataStore } from "../../store/gameDataStore";
import { usePageStore } from "../../store/pages/pageStore";
import {
  openPlanet,
  useInspectorStore,
  type EntityRef,
  type Entry,
} from "../../store/inspectorStore";
import { armSession, resetStores } from "../../store/storeFixture";
import { detail } from "../../test/builders";
import { flush } from "../../test/flush";
import { mockedIpc } from "../../test/ipc";
import { inSystem, openWith } from "../../test/session";
import { Breadcrumb, Inspector } from "./Inspector";

bindStores();

const EMPIRE = countryNode();
const RENAMED = {
  ...EMPIRE,
  name: { key: "Check Rename", literal: true, variables: [] },
  name_key: "Check Rename",
};
const PAGE: Entry = { ref: { kind: "country", id: EMPIRE.id }, label: "Test Empire" };

beforeEach(() => {
  resetStores();
  armSession();
});

describe("the breadcrumb", () => {
  it("names an open empire page by the empire's name as it now stands", async () => {
    await openWith(OPEN_RESULT, { galaxy: { countries: [RENAMED] } });
    useInspectorStore.setState({
      stack: [{ ref: { kind: "system", id: 1 }, label: "Sol" }, PAGE],
    });

    const html = renderToStaticMarkup(<Breadcrumb />);
    expect(html).toContain('<span class="here">Check Rename</span>');
    expect(html).not.toContain("Test Empire");
    expect(html).toContain("Sol");
  });

  it("says each name in full on hover, and the whole path where arrows keep it to a line", () => {
    const stack: Entry[] = [
      { ref: { kind: "system", id: 1 }, label: "Alpha Centauri" },
      {
        ref: { kind: "leader", country: 9, id: 4 },
        label: "Archduchess Ilvanna of the Long Night",
      },
    ];
    useInspectorStore.setState({ stack });
    const html = renderToStaticMarkup(<Breadcrumb />);
    expect(html).toMatch(/title="Alpha Centauri"><span class="sep">›<\/span><button/);
    expect(html).toContain('title="Archduchess Ilvanna of the Long Night"');
    expect(html).toContain('<span class="ins-path">');

    const none = { label: "Next", entry: undefined };
    expect(
      renderToStaticMarkup(<Breadcrumb siblings={{ previous: none, next: none }} />),
    ).toContain(
      'class="ins-path" title="Galaxy › Alpha Centauri › Archduchess Ilvanna of the Long Night"',
    );
  });

  it("keeps the label a page opened with for a country the galaxy does not list", async () => {
    await openWith(OPEN_RESULT, { galaxy: { countries: [] } });
    useInspectorStore.setState({ stack: [{ ref: { kind: "system", id: 1 }, label: "Sol" }, PAGE] });

    expect(renderToStaticMarkup(<Breadcrumb />)).toContain('<span class="here">Test Empire</span>');
  });

  it("names an open planet page by the planet's name as its page was last read", async () => {
    await openWith(OPEN_RESULT, { galaxy: { countries: [] } });
    const MOON: Entry = { ref: { kind: "body", system: 1, id: 141 }, label: "Shuckon Ia" };
    useInspectorStore.setState({ stack: [{ ref: { kind: "system", id: 1 }, label: "Sol" }, MOON] });
    holdPage(
      "planet",
      141,
      planetPage({
        id: 141,
        name: { key: "Pebble", literal: true, variables: [] },
        name_key: "Pebble",
      }),
    );
    expect(renderToStaticMarkup(<Breadcrumb />)).toContain('<span class="here">Pebble</span>');

    usePageStore.getState().clear();
    expect(renderToStaticMarkup(<Breadcrumb />)).toContain('<span class="here">Shuckon Ia</span>');
  });
});

describe("the breadcrumb of a page whose name has to be read", () => {
  const variables = [{ name: "NUMERAL", value: { key: "III", literal: true, variables: [] } }];
  const name = { key: "NAME_FORMAT", literal: false, variables };
  const NAMED = { name, name_key: name.key };
  const BODY: Entry = { ref: { kind: "body", system: 1, id: 141 }, label: "Shuckon Ia" };
  const last = (page: Entry) => {
    useInspectorStore.setState({ stack: [{ ref: { kind: "system", id: 1 }, label: "Sol" }, page] });
    return /class="here">(.*?)</.exec(renderToStaticMarkup(<Breadcrumb />))?.[1];
  };

  it("keeps the label it was opened with while it waits and once the read fails", async () => {
    await openWith(OPEN_RESULT, { galaxy: { countries: [{ ...EMPIRE, ...NAMED }] } });
    holdPage("planet", 141, planetPage({ id: 141, ...NAMED }));
    let fail: () => void = () => undefined;
    mockedIpc.resolveNames.mockImplementation(
      () => new Promise((_, no) => (fail = () => no(new Error("the app is closing")))),
    );
    useGameDataStore.setState({ status: "ready" });
    expect(last(PAGE)).toBe("Test Empire");
    expect(last(BODY)).toBe("Shuckon Ia");
    expect(last({ ...PAGE, label: "" })).toBe("");
    await flush();
    fail();
    await flush();
    expect(last(PAGE)).toBe("Test Empire");
    expect(last(BODY)).toBe("Shuckon Ia");
    expect(last({ ...PAGE, label: "" })).toBe(`country #${EMPIRE.id}`);
  });
});

describe("a page's heading", () => {
  const WORMHOLE = { bypass: 1, kind: "wormhole", partner: null, x: 0, y: 200 };

  it.each<[EntityRef, string]>([
    [{ kind: "megastructure", id: 6 }, "Think Tank (stage 3)"],
    [{ kind: "wormhole", system: 1, id: 31 }, "Alpha Centauri Wormhole"],
  ])("names %j as its crumb does, whatever it was opened as", async (ref, name) => {
    await openWith(OPEN_RESULT);
    inSystem(
      systemDetails({
        id: 1,
        megastructures: [megastructureSummary({ id: 6, kind: "think_tank_3" })],
        wormholes: [{ id: 31, ...WORMHOLE }],
      }),
    );
    useInspectorStore.setState({ stack: [{ ref, label: "as opened" }], tab: "overview" });

    const html = renderToStaticMarkup(<Inspector />);
    expect(html).toContain(`<span class="here">${name}</span>`);
    expect(html).toContain(`<span class="name">${name}</span>`);
    expect(html).not.toContain("as opened");
  });
});

describe("the page of a planet no system lists", () => {
  it("says so where the planet is gone", async () => {
    await openWith(OPEN_RESULT);
    const why = { kind: "not_found", message: detail("planet #141 not found") };
    mockedIpc.getPlanetPage.mockRejectedValue(why);
    mockedIpc.getEntity.mockRejectedValue(why);
    openPlanet(141, "Pebble");
    await readPage("view", { addr: { kind: "planet", id: 141 }, path: [] });

    const html = renderToStaticMarkup(<Inspector />);
    expect(html).toContain('<span class="here">Pebble</span>');
    expect(html).toContain("planet #141 not found");
  });

  it("is drawn from its own read, with no system to open", async () => {
    await openWith(OPEN_RESULT);
    const page = planetPage({ id: 141, system: null });
    holdPage("planet", 141, page);
    const alone = [planetSummary({ id: 141, name: page.name, name_key: page.name_key })];
    const ask = { id: 141, system: NULL_ID };
    holdPage("unlisted", ask, systemDetails({ id: NULL_ID, planets: alone }));
    openPlanet(141, "Pebble");

    const html = renderToStaticMarkup(<Inspector />);
    expect(html).toContain(">About<");
    expect(html).not.toContain(String(NULL_ID));
  });
});
