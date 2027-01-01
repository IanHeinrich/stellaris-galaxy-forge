import type { ReactElement, ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, expect, it, vi } from "vitest";

vi.mock("zustand", () => import("../../test/zustandSnapshot"));
vi.mock("react", async () => ({
  ...(await (await import("../../test/hookHost")).hostedReact()),
  useMemo: (make: () => unknown) => make(),
}));

import type { SearchHit } from "../../generated/SearchHit";
import { WATCH_COLOURS } from "../../lib/watchlist";
import { useEditorStore } from "../../store/editorStore";
import { useWatchlistStore } from "../../store/galaxy/watchlistStore";
import { countryNode, OPEN_RESULT } from "../../store/fixture";
import { resetSession, session } from "../../store/sessionFixture";
import { drawnBy, lastDrawn } from "../../test/drawn";
import { hookHost } from "../../test/hookHost";
import { mockedIpc } from "../../test/ipc";
import { PinnedRows } from "./Pins";
import { usePartRows } from "./partRows";
import { parseQuery } from "./query";
import { Search } from "./Search";
import { useLeadersStore } from "../../store/leaders/leadersStore";
import { name } from "../../test/builders";

/** The component `element` is of, run as React runs it. */
const run = (element: ReactElement) =>
  (element.type as (props: unknown) => ReactElement<{ children?: ReactNode }>)(element.props);

const VEIL: SearchHit = {
  kind: "nebula",
  id: 0,
  name: { key: "Veil", literal: true, variables: [] },
  name_key: "Veil",
  system_id: null,
  owner: null,
  country_type: null,
  system_count: 2,
  planet_class: null,
  position: [0, 0],
  matched_on: null,
};

const noop = () => undefined;

/** The palette, with its field as drawn last. */
function palette() {
  const host = hookHost(() =>
    drawnBy(() => {
      run(run(<Search />));
      return "";
    }),
  );
  const field = () => {
    host.render();
    return lastDrawn(({ props }) => props.role === "combobox", "the field") as {
      onFocus(): void;
      onKeyDown(e: unknown): void;
      "aria-activedescendant"?: string;
    };
  };
  const press = (key: string) =>
    field().onKeyDown({ key, preventDefault: () => {}, ctrlKey: false, metaKey: false });
  return { field, press };
}

/** The id of the option drawn last as the one highlighted. */
const highlightedId = () =>
  lastDrawn(({ props }) => props.role === "option" && props["aria-selected"] === true, "an option")
    .id;

beforeEach(async () => {
  vi.stubGlobal("window", { addEventListener: noop, removeEventListener: noop });
  resetSession();
  mockedIpc.openDocument.mockResolvedValue(OPEN_RESULT);
  await session().openSave(OPEN_RESULT.path);
});

it("names the highlighted row in the field, a pinned search or a hit below it", () => {
  useWatchlistStore.setState({
    entries: [{ query: "gaia", colour: WATCH_COLOURS[0], shown: true }],
  });
  useEditorStore.setState({ recentHits: [VEIL] });
  const { field, press } = palette();
  expect(field()["aria-activedescendant"]).toBeUndefined();

  field().onFocus();
  const first = field()["aria-activedescendant"];
  expect(first).toBe("search-palette-row-0");
  drawnBy(() => renderToStaticMarkup(<PinnedRows active={0} onHover={noop} onRun={noop} />));
  expect(highlightedId()).toBe(first);

  press("ArrowDown");
  expect(field()["aria-activedescendant"]).toBe("search-palette-row-1");
  expect(highlightedId()).toBe("search-palette-row-1");
});

it("opens a part of an empire by what it is called, the player's empire first", async () => {
  const countries = [
    countryNode({ id: 21, name: name("Yondar Hive"), name_key: "Yondar Hive", system_count: 90 }),
    countryNode({
      id: 22,
      name: name("Steccashian League"),
      name_key: "Steccashian League",
      system_count: 3,
    }),
  ];
  const galaxy = { ...OPEN_RESULT.galaxy, countries, player_country: 22 };
  mockedIpc.openDocument.mockResolvedValue({ ...OPEN_RESULT, galaxy });
  await session().openSave(OPEN_RESULT.path);

  const useRows = (query: string) =>
    usePartRows(parseQuery(query)).map((row) => [row.name(), row.subline]);
  expect(useRows("relics")).toEqual([
    ["Relics", "Your empire"],
    ["Relics", "Yondar Hive"],
  ]);
  usePartRows(parseQuery("e:leaders yondar"))[0].activate(false);
  expect(useLeadersStore.getState().country).toBe(21);
  expect(useRows("p:relics")).toEqual([]);
});
