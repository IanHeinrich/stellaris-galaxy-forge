import { expect, it } from "vitest";
import { chanceText, reasonText } from "./chances";

it("gives a percentage as about right, a range, or a word", () => {
  expect(chanceText({ kind: "about", percent: 20 })).toBe("About 20%");
  expect(chanceText({ kind: "between", least: 5, most: 25 })).toBe("Between 5% and 25%");
  expect(chanceText({ kind: "between", least: 0, most: 10 })).toBe("Up to 10%");
  expect(chanceText({ kind: "very_unlikely" })).toBe("Very unlikely");
  expect(chanceText({ kind: "unread" })).toBe("Can't tell");
});

it("says what makes a technology more or less likely", () => {
  const name = "Materialist";
  const said = [true, false].flatMap((more) =>
    [true, false].map((having) => reasonText({ more, with: having, name })),
  );
  expect(said).toEqual([
    "More likely with Materialist",
    "More likely without Materialist",
    "Less likely with Materialist",
    "Less likely without Materialist",
  ]);
});
