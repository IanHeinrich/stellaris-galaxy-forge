import { afterEach, expect, it, vi } from "vitest";
import { useGameDataStore } from "../../store/gameDataStore";
import { resetStores } from "../../store/storeFixture";
import { countryNode } from "../../test/builders";
import { ownerColors } from "../visual/ownerColors";
import { draftedCountry, empireLookOp, independentPart, lookWith } from "./empireLook";

const NO_PALETTE = new Map();

afterEach(resetStores);

/** An empire of a 4.5 save whose map uses the flag's two colours, which its last two repeat. */
const FLAGGED = countryNode({
  colors: ["red", "blue", "red", "blue"],
  painted_border: "red",
  painted_fill: "blue",
  has_map_colors: true,
  flag_icon: { category: "pointy", file: "flag_pointy_2.dds" },
  flag_background: { category: "backgrounds", file: "00_solid.dds" },
});
const OWN_COLOURS = countryNode({
  ...FLAGGED,
  colors: ["red", "blue", "gold", "teal"],
  use_map_color: true,
  border_color: "gold",
  fill_color: "teal",
  painted_border: "gold",
  painted_fill: "teal",
});
const FLAG = {
  icon_category: "pointy",
  icon_file: "flag_pointy_2.dds",
  background: "00_solid.dds",
  primary: "red",
  secondary: "blue",
};
const setFlag = (change: object) => ({
  type: "SetEmpireFlag",
  country: 7,
  flag: { ...FLAG, ...change },
});
const setMap = (colors: object | null) => ({ type: "SetEmpireMapColors", country: 7, colors });

it("makes no edit of a draft that changes nothing", () => {
  expect(empireLookOp(FLAGGED, {})).toBeNull();
  expect(empireLookOp(FLAGGED, { name: "  Test Empire " })).toBeNull();
  expect(empireLookOp(FLAGGED, { name: "   " })).toBeNull();
  expect(empireLookOp(FLAGGED, { border: "gold" })).toBeNull();
});

it("renames only where the player typed another name", () => {
  const named = (name: string) =>
    countryNode({ ...FLAGGED, name: { key: name, literal: true, variables: [] }, name_key: name });
  const spaced = named("Kel ");
  expect(empireLookOp(spaced, {})).toBeNull();
  expect(empireLookOp(spaced, { name: "Kel" })).toBeNull();
  expect(empireLookOp(spaced, { primary: "gold" })).toEqual(setFlag({ primary: "gold" }));
  expect(empireLookOp(spaced, { name: "Kell" })).toEqual({
    type: "RenameEmpire",
    country: 7,
    name: "Kell",
  });
});

it("calls an empire whose name is still being read by its id", () => {
  const key = "EMPIRE_NAME_FORMAT";
  const value = { key: "NAME_Kel", literal: false, variables: [] };
  const name = { key, literal: false, variables: [{ name: "1", value }] };
  useGameDataStore.setState({ status: "ready", names: new Map(), requestName: vi.fn() });
  const op = empireLookOp(countryNode({ ...OWN_COLOURS, name, name_key: key }), {
    primary: "gold",
    fill: "red",
  });
  expect(op).toMatchObject({
    description: { key: "ops.changed_empire_flag_and_colours", args: { empire: "country #7" } },
  });
});

it("sends a change alone, and several as one step with the map's colours last", () => {
  expect(empireLookOp(FLAGGED, { primary: "gold" })).toEqual(setFlag({ primary: "gold" }));
  expect(empireLookOp(OWN_COLOURS, { fill: "red" })).toEqual(
    setMap({ border: "gold", fill: "red" }),
  );
  expect(empireLookOp(FLAGGED, { name: " Kel ", primary: "gold", independent: true })).toEqual({
    type: "Batch",
    description: {
      key: "ops.renamed_empire_and_changed_look",
      args: { empire: "Test Empire", name: "Kel" },
    },
    ops: [
      { type: "RenameEmpire", country: 7, name: "Kel" },
      setFlag({ primary: "gold" }),
      setMap({ border: "red", fill: "blue" }),
    ],
  });
  expect(empireLookOp(OWN_COLOURS, { secondary: "gold", independent: false })).toEqual({
    type: "Batch",
    description: { key: "ops.changed_empire_flag_and_colours", args: { empire: "Test Empire" } },
    ops: [setFlag({ secondary: "gold" }), setMap(null)],
  });
});

it("leaves alone the flag of an empire without one, and the map colours of a save without them", () => {
  const bare = countryNode({ use_map_color: true, has_map_colors: true });
  expect(empireLookOp(bare, { primary: "gold", border: "gold" })).toEqual(
    setMap({ border: "gold", fill: "fixture_blue" }),
  );
  const old = { ...FLAGGED, has_map_colors: false };
  expect(empireLookOp(old, { independent: true, border: "gold" })).toBeNull();
});

it("starts the empire's own map colours from what the map shows", () => {
  const draft = { primary: "gold" };
  expect(lookWith(FLAGGED, draft)).toMatchObject({ border: "gold", fill: "blue" });
  const on = independentPart(FLAGGED, draft, true, NO_PALETTE);
  expect(on).toEqual({ independent: true, border: "gold", fill: "blue" });

  const off = independentPart(OWN_COLOURS, {}, false, NO_PALETTE);
  expect(lookWith(OWN_COLOURS, off)).toMatchObject({ border: "red", fill: "blue" });
  const again = independentPart(OWN_COLOURS, off, true, NO_PALETTE);
  expect(again).toEqual({ independent: true, border: "gold", fill: "teal" });
});

it("starts the map fill from the flag colour the map fills with, the third where that is further from the border", () => {
  const colour = (name: string, map: string) => ({ name, map, flag: map, ship: map });
  const palette = new Map(
    [
      colour("dark_brown", "#6b4428"),
      colour("green", "#2e6629"),
      colour("black", "#1b1b1b"),
      colour("white", "#ffffff"),
    ].map((c) => [c.name, c]),
  );
  const three = countryNode({
    ...FLAGGED,
    colors: ["dark_brown", "green", "black"],
    painted_border: "dark_brown",
    painted_fill: "green",
  });
  const on = independentPart(three, {}, true, palette);
  expect(on).toEqual({ independent: true, border: "dark_brown", fill: "black" });
  expect(ownerColors(draftedCountry(three, on), 0, palette)).toEqual(
    ownerColors(three, 0, palette),
  );
  expect(empireLookOp(three, on)).toEqual(setMap({ border: "dark_brown", fill: "black" }));
  // A secondary chosen before the tick can be the further one.
  const white = { secondary: "white" };
  expect(independentPart(three, white, true, palette)).toMatchObject({ fill: "white" });
});

it("gives the country as a save of the draft leaves it", () => {
  expect(draftedCountry(FLAGGED, {})).toBe(FLAGGED);
  const emblem = "blocky/flag_blocky_1.dds";
  expect(draftedCountry(FLAGGED, { primary: "gold", emblem })).toMatchObject({
    colors: ["gold", "blue", "gold", "blue"],
    painted_border: "gold",
    painted_fill: "blue",
    border_color: null,
    flag_icon: { category: "blocky", file: "flag_blocky_1.dds" },
    flag_background: { category: "backgrounds", file: "00_solid.dds" },
  });
  // A stored map colour that differs from the flag's stays while the map doesn't use it.
  const stored = { ...FLAGGED, colors: ["red", "blue", "gold", "blue"] };
  expect(draftedCountry(stored, { primary: "teal" }).colors).toEqual([
    "teal",
    "blue",
    "gold",
    "blue",
  ]);
  expect(draftedCountry(OWN_COLOURS, { independent: false })).toMatchObject({
    colors: ["red", "blue", "red", "blue"],
    use_map_color: false,
    border_color: null,
    painted_border: "red",
  });
  expect(draftedCountry(OWN_COLOURS, { border: "red" })).toMatchObject({
    colors: ["red", "blue", "red", "teal"],
    border_color: "red",
    painted_border: "red",
  });
});
