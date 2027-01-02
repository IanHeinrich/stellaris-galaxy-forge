import { beforeEach, describe, expect, it } from "vitest";
import type { OwnerEntry } from "../../lib/empires/ownership";
import { PICKED_COLORS, PLAIN_COLORS } from "../../lib/empires/standings";
import { useMapChromeStore } from "../mapChromeStore";
import { holdPage } from "../pages/pageFixture";
import { resetStores } from "../storeFixture";
import { mapTable, useDiplomacyMapStore } from "./diplomacyMapStore";

const OWN = { outline: 1, fill: 2 };
const entry = (id: number): OwnerEntry => ({ id, label: "", colors: OWN, kind: "country" });
const TABLE = new Map([1, 2].map((id) => [id, entry(id)]));
const map = () => useDiplomacyMapStore.getState();

beforeEach(() => {
  resetStores();
  map().reset();
  holdPage("standings", null, {
    empires: [
      { country: 1, kind: "empire" },
      { country: 2, kind: "empire" },
    ],
    blocs: [],
    pairs: [],
  });
});

describe("the map of diplomacy", () => {
  it("leaves the empires their own colours until it is shown, and once it is hidden", () => {
    expect(mapTable(TABLE)).toBe(TABLE);
    map().show();
    expect(mapTable(TABLE).get(1)?.colors).toEqual(PLAIN_COLORS);
    map().hide();
    expect(mapTable(TABLE)).toBe(TABLE);
  });

  it("opens by opinion for the empire it is shown for", () => {
    map().show(2);
    expect(map().shown).toBe("opinion");
    expect(mapTable(TABLE).get(2)?.colors).toEqual(PICKED_COLORS);
  });

  it("gives the same table while nothing changed", () => {
    map().show();
    expect(mapTable(TABLE)).toBe(mapTable(TABLE));
  });

  it("turns the empires' borders on, as they carry the colours", () => {
    useMapChromeStore.getState().setLayerQuietly("owners", false);
    map().show();
    expect(useMapChromeStore.getState().layers.owners).toBe(true);
  });
});
