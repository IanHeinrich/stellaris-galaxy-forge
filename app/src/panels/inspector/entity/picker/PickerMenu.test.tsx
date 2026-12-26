import { afterEach, beforeEach, expect, it, vi } from "vitest";

vi.mock("../../../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("../../../useOutsidePress", () => ({ useOutsidePress: () => undefined }));
vi.mock("zustand", () => import("../../../../test/zustandSnapshot"));
vi.mock("react", async () => ({
  ...(await (await import("../../../../test/hookHost")).hostedReact()),
  useLayoutEffect: () => undefined,
}));

import type { PickTarget } from "../../../../lib/details/picker";
import { useDepositPickerStore } from "../../../../store/bodies/depositPickerStore";
import { useLeaderPickerStore } from "../../../../store/leaders/leaderPickerStore";
import {
  useSpeciesTraitPickerStore,
  useTraitPickerStore,
} from "../../../../store/leaders/traitPickerStore";
import { drawnBy, lastDrawn } from "../../../../test/drawn";
import { hookHost } from "../../../../test/hookHost";
import { DEPOSIT_PICKERS } from "../bodies/deposits/DepositPicker";
import { LEADER_PICKER } from "../leaders/LeaderPicker";
import { SPECIES_TRAIT_PICKER } from "../leaders/SpeciesTraitPicker";
import { TRAIT_PICKER } from "../leaders/TraitPicker";
import { PickerMenu, type PickerHook, type PickerItem } from "./PickerMenu";
import type { PickerKind } from "./EntityPicker";

/** As much of an element as the menu asks of one. */
class Drawn {
  isConnected = true;
  focus = vi.fn();
  closest = () => null;
}

const page = { activeElement: null as unknown, body: new Drawn() };

beforeEach(() => {
  vi.stubGlobal("Element", Drawn);
  vi.stubGlobal("document", {
    get activeElement() {
      return page.activeElement;
    },
    body: page.body,
  });
});
afterEach(() => vi.unstubAllGlobals());

type Hook = PickerHook<string, unknown, PickTarget>;
const LEADERS = { store: useLeaderPickerStore as unknown as Hook, words: LEADER_PICKER.words };
const DEPOSITS = {
  store: useDepositPickerStore as unknown as Hook,
  words: DEPOSIT_PICKERS.deposits.words,
};
const LEADER_TRAITS = { store: useTraitPickerStore as unknown as Hook, words: TRAIT_PICKER.words };
const SPECIES_TRAITS = {
  store: useSpeciesTraitPickerStore as unknown as Hook,
  words: SPECIES_TRAIT_PICKER.words,
};

const button = { text: "Add", label: "Add", title: "Add" };

/** A menu listing `rows` with one picker's store and words, its search drawn as `search`. */
function menuOf(of: Pick<PickerKind<string, string, unknown>, "words"> & { store: Hook }) {
  const onAdd = vi.fn();
  const kind = {
    ...of,
    chips: [],
    item: (row: string): PickerItem => ({
      key: row,
      label: row,
      description: null,
      effects: [],
      art: null,
      buttons: [button],
    }),
    onAdd,
  } as unknown as PickerKind<string, string, unknown, undefined, PickTarget>;
  let rows: string[] | null = ["a", "b"];
  const host = hookHost(() =>
    drawnBy(() => {
      const sections = rows === null ? null : [{ title: "", rows }];
      PickerMenu({ kind, chips: [], sections, idPrefix: "row" });
      return "";
    }),
  );
  const search = new Drawn();
  host.render();
  const input = lastDrawn(({ props }) => props.type === "search", "the search");
  (input.ref as { current: unknown }).current = search;
  return {
    onAdd,
    search,
    list(next: string[] | null) {
      rows = next;
      host.render();
    },
    /** Presses `row`'s button, which takes the focus, and gives the row's element. */
    press(row: string): Drawn {
      const drawn = lastDrawn(
        ({ props }) => (props.item as PickerItem | undefined)?.key === row && "onAdd" in props,
        row,
      );
      const el = new Drawn();
      page.activeElement = new Drawn();
      (drawn.onAdd as (button: number, el: unknown) => void)(0, el);
      host.render();
      return el;
    },
    enter(repeat: boolean) {
      const menu = lastDrawn(({ props }) => "onKeyDown" in props, "the menu");
      const event = { preventDefault: vi.fn(), stopPropagation: vi.fn() };
      (menu.onKeyDown as (e: unknown) => void)({ ...event, key: "Enter", repeat, target: search });
    },
  };
}

it("goes back to the search once the list lands without the row added", () => {
  const menu = menuOf(LEADERS);
  const row = menu.press("a");
  expect(menu.search.focus, "the row is still listed").not.toHaveBeenCalled();

  row.isConnected = false;
  page.activeElement = page.body;
  menu.list(null);
  expect(menu.search.focus, "the list is still being read").not.toHaveBeenCalled();
  menu.list(["b"]);
  expect(menu.search.focus).toHaveBeenCalledTimes(1);
  menu.list(["b"]);
  expect(menu.search.focus).toHaveBeenCalledTimes(1);
});

it("leaves the focus on a button whose row stays, and where the player moved it", () => {
  const menu = menuOf(DEPOSITS);
  menu.press("a");
  const row = menu.press("a");
  menu.list(["a", "b"]);
  expect(menu.onAdd).toHaveBeenCalledTimes(2);

  row.isConnected = false;
  menu.list(["b"]);
  expect(menu.search.focus).not.toHaveBeenCalled();
});

it.each([
  ["leader once, as an add takes its row away", LEADERS, 1],
  ["leader's trait once", LEADER_TRAITS, 1],
  ["species' trait once", SPECIES_TRAITS, 1],
  ["deposit each time, as its row stays", DEPOSITS, 3],
])("adds for a held Enter a %s", (_, of, adds) => {
  const menu = menuOf(of);
  menu.enter(false);
  menu.enter(true);
  menu.enter(true);
  expect(menu.onAdd).toHaveBeenCalledTimes(adds);
});
