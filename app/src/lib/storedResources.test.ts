import { describe, expect, it } from "vitest";
import type { StrategicResourceView } from "../generated/StrategicResourceView";
import {
  resourcePickRows,
  resourcePickSections,
  setStoredResourceOp,
  storedRows,
} from "./storedResources";

const define = (key: string, source: string | null = null): StrategicResourceView => ({
  key,
  name: key.toUpperCase(),
  icon: null,
  max: null,
  source,
});

const DEFINED = [define("energy"), define("nanites"), define("alloys"), define("zinc", "Metals")];

describe("the rows of an empire's stored resources", () => {
  it("keep the app's order with a picked resource at 0, and stay once it is held", () => {
    const names = (picked: string[], held: [string, number][]) =>
      storedRows(
        held.map(([resource, amount]) => ({ resource, amount })),
        DEFINED,
        picked,
      ).map((row) => [row.resource, row.amount]);
    expect(names([], [["energy", 5]])).toEqual([
      ["energy", 5],
      ["alloys", 0],
    ]);
    expect(names(["nanites"], [])).toEqual([
      ["energy", 0],
      ["alloys", 0],
      ["nanites", 0],
    ]);
    expect(names(["nanites"], [["nanites", 2]])).toContainEqual(["nanites", 2]);
  });
});

describe("the op of an amount", () => {
  it("names every resource before one the install does not define", () => {
    const after = (resource: string) => {
      const op = setStoredResourceOp(3, resource, 1, DEFINED);
      return op.type === "SetStoredResource" ? op.after : null;
    };
    expect(after("energy")).toEqual([]);
    expect(after("alloys")).toEqual(["energy", "nanites"]);
    expect(after("gone")).toEqual(["energy", "nanites", "alloys", "zinc"]);
  });
});

describe("the picker's sections", () => {
  it("narrow to the search and leave out a group with nothing left", () => {
    const rows = resourcePickRows(DEFINED, ["energy"]);
    const titles = (query: string) =>
      resourcePickSections(rows, query).map((s) => [s.title, s.rows.map((r) => r.resource)]);
    expect(titles("")).toEqual([
      ["Stellaris", ["alloys", "nanites"]],
      ["Metals", ["zinc"]],
    ]);
    expect(titles(" zin")).toEqual([["Metals", ["zinc"]]]);
  });
});
