import { describe, expect, it } from "vitest";
import { nameFirst, pickerSections, searchText } from "../lib/details/picker";
import { ethicPickSections } from "../lib/empires/government";
import { matchesStored, resourcePickSections } from "../lib/empires/storedResources";
import { leaderPickSections } from "../lib/leaders/leaderRoster";
import { traitPickSections } from "../lib/leaders/leaderTraits";
import { speciesTraitPickSections } from "../lib/leaders/speciesTraits";
import { matchingAmbientObjects } from "../lib/megastructures/ambientObjectAdd";
import { matchingEntries } from "../lib/megastructures/megastructureStagePick";
import { comboMatches } from "./comboMatches";
import { iconPickerRows } from "./iconPickerRows";

/** One row named `name`, with the fields each picker's filter reads. */
const named = (name: string) =>
  ({
    name,
    label: name,
    key: "row",
    resource: "row",
    source: null,
    usual: true,
    search: searchText([name, "row"]),
    view: { kind: "positive", source: null },
    pick: { kind: "paragon" },
    unnamed: false,
    chains: [],
  }) as never;

/** How many rows each picker finds for `query` in a list of the one named `name`. */
const PICKERS: Record<string, (name: string, query: string) => number> = {
  "a planet's": (name, query) => pickerSections([named(name)], "All", query, () => true, "").length,
  ethics: (name, query) => ethicPickSections([named(name)], query).length,
  resources: (name, query) => resourcePickSections([named(name)], query).length,
  "stored resources": (name, query) => Number(matchesStored(named(name), query)),
  leaders: (name, query) => leaderPickSections([named(name)], "All", query).length,
  "leader traits": (name, query) => traitPickSections([named(name)], "All", query).length,
  "species traits": (name, query) => speciesTraitPickSections([named(name)], "All", query).length,
  "ambient objects": (name, query) => matchingAmbientObjects([named(name)], query).length,
  megastructures: (name, query) => matchingEntries([named(name)], query).length,
  "a combo field's": (name, query) => comboMatches([named(name)], query).length,
  icons: (name, query) => iconPickerRows([named(name)], query).length,
};

describe.each(Object.entries(PICKERS))("the search of the %s picker", (_, found) => {
  it("minds no apostrophes, accents or capitals", () => {
    expect(found("Barnard's \u00c9toile", " barnards ETOILE ")).toBe(1);
    expect(found("Barnards Etoile", "barnard\u2019s \u00e9toile")).toBe(1);
    expect(found("Barnard's \u00c9toile", "wolf")).toBe(0);
  });
});

it("puts a name it matches without its apostrophe before the other matches", () => {
  const row = (name: string) => ({ name });
  const [star, other] = [row("Barnard\u2019s Star"), row("Sol")];
  expect(nameFirst([{ title: "Stars", rows: [other, star] }], "barnards", (r) => [r.name])).toEqual(
    [
      { title: "Stars", rows: [star] },
      { title: "Other matches", rows: [other] },
    ],
  );
});
