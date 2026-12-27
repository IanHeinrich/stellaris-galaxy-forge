import { expect, it } from "vitest";
import { countryNode } from "../../test/builders";
import { draftedCountry, empireLook, empireLookOp, independentPart, lookWith } from "./empireLook";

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
  const on = independentPart(FLAGGED, lookWith(FLAGGED, draft), true);
  expect(on).toEqual({ independent: true, border: "gold", fill: "blue" });

  const off = independentPart(OWN_COLOURS, empireLook(OWN_COLOURS), false);
  expect(lookWith(OWN_COLOURS, off)).toMatchObject({ border: "red", fill: "blue" });
  const again = independentPart(OWN_COLOURS, lookWith(OWN_COLOURS, off), true);
  expect(again).toEqual({ independent: true, border: "gold", fill: "teal" });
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
