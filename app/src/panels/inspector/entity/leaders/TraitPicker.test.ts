import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../../../test/zustandSnapshot"));
vi.mock("react", async () => (await import("../../../../test/hookHost")).hostedReact());

import type { LeaderTraitView } from "../../../../generated/LeaderTraitView";
import { bindStores } from "../../../../store/bindStores";
import { useFileSessionStore } from "../../../../store/fileSessionStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useTraitPickerStore } from "../../../../store/leaders/traitPickerStore";
import { resetStores } from "../../../../store/storeFixture";
import {
  leaderTraitView as trait,
  leaderView,
  saveMeta,
  speciesTraitView,
  speciesView,
} from "../../../../test/builders";
import { traitPickRows } from "../../../../lib/leaders/leaderTraits";
import { speciesTraitPickRows } from "../../../../lib/leaders/speciesTraits";
import { hookHost } from "../../../../test/hookHost";
import { usePickerDetail, usePickerKind } from "../picker/usePickerKind";
import { SPECIES_TRAIT_PICKER } from "./SpeciesTraitPicker";
import { TRAIT_PICKER } from "./TraitPicker";

bindStores();

const DOCTOR = "leader_trait_doctor";
const DOCTORS = [
  trait("doctor", "Doctor"),
  trait("doctor_2", "Doctor II", { replaces: [DOCTOR] }),
  trait("doctor_3", "Doctor III", { replaces: [`${DOCTOR}_2`, DOCTOR] }),
  // A mod's, beside the second level.
  trait("doctor_enhanced", "Enhanced Doctor", {
    replaces: [DOCTOR],
    family: `${DOCTOR}_enhanced`,
  }),
];

/** The picker's list for a leader of `leaderClass` who has `traits`: each heading with its rows. */
function listed(defs: readonly LeaderTraitView[], traits: string[], leaderClass = "scientist") {
  useGameDataStore.setState({ leaderTraits: new Map(defs.map((view) => [view.key, view])) });
  const leader = leaderView({ class: leaderClass, traits });
  const target = { key: "leader:14", leader, country: 0 };
  void useTraitPickerStore.getState().open(target);
  const host = hookHost(() => usePickerKind(TRAIT_PICKER, target));
  const sections = host.render().sections ?? [];
  host.unmount();
  return sections.map(({ title, rows }) => ({ title, items: rows.map(TRAIT_PICKER.item) }));
}

/** Each row's name, its tags and what its button says, or why it is off. */
function rows(...args: Parameters<typeof listed>) {
  return listed(...args).flatMap(({ items }) =>
    items.map(({ label, tags = [], buttons: [add] }) => ({
      label,
      tags,
      add: add.disabled ? add.title : add.label,
    })),
  );
}

/** What the details say of the row `label` of a commander's list, in a save that has `dlcs`. */
function card(defs: readonly LeaderTraitView[], label: string, dlcs: readonly string[] = []) {
  const row = traitPickRows(
    defs,
    leaderView({ class: "commander", traits: [] }),
    null,
    new Map(),
    useTraitPickerStore.getState().levels,
    dlcs,
  ).find((each) => each.label === label);
  return hookHost(() => usePickerDetail(TRAIT_PICKER, row)).render().card;
}

beforeEach(() => {
  resetStores();
  useGameDataStore.setState({ status: "ready" });
});

describe("a trait beside another's levels", () => {
  it("has a row of its own, which a leader with the other's highest level can add", () => {
    expect(rows(DOCTORS, [`${DOCTOR}_3`])).toEqual([
      { label: "Doctor III", tags: ["Levels 1 to 3"], add: "This leader already has it" },
      { label: "Enhanced Doctor", tags: [], add: "Add Enhanced Doctor" },
    ]);
  });

  it("holds back only the level it replaces", () => {
    expect(rows(DOCTORS, [`${DOCTOR}_enhanced`])).toEqual([
      { label: "Doctor II", tags: ["Levels 1 to 3"], add: "Add Doctor II" },
      { label: "Enhanced Doctor", tags: [], add: "This leader already has it" },
    ]);
    useTraitPickerStore.getState().setLevel(DOCTOR, DOCTOR);
    expect(rows(DOCTORS, [`${DOCTOR}_enhanced`])[0]).toEqual({
      label: "Doctor",
      tags: ["Levels 1 to 3"],
      add: "This leader already has a higher level of it",
    });
  });
});

const MANIACAL = "leader_trait_maniacal";
const MANIACS = [
  trait("maniacal", "Maniacal"),
  trait("maniacal_2", "Maniacal II", { replaces: [MANIACAL] }),
  trait("maniacal_3", "Maniacal III", {
    classes: ["commander", "scientist"],
    replaces: [`${MANIACAL}_2`, MANIACAL],
  }),
  trait("bold", "Bold", { classes: ["commander"] }),
];

it("says whose level a row under the leader's own class offers", () => {
  const forCommander = () => rows(MANIACS, [], "commander")[1];
  expect(listed(MANIACS, [], "commander")).toMatchObject([{ title: "Commander traits" }]);
  expect(forCommander()).toMatchObject({
    label: "Maniacal",
    tags: ["Scientist", "Levels 1 to 3"],
  });
  expect(card(MANIACS, "Maniacal")).toMatchObject({
    category: "Trait · Scientist",
  });
  useTraitPickerStore.getState().setLevel(MANIACAL, `${MANIACAL}_3`);
  expect(card(MANIACS, "Maniacal III")).toMatchObject({ category: "Trait" });
  expect(forCommander()).toMatchObject({ label: "Maniacal III", tags: ["Levels 1 to 3"] });
});

it("warns of the DLC a trait needs only where the save lacks it, as a civic does", () => {
  const defs = [trait("bold", "Bold", { dlcs: ["Galactic Paragons", "Overlord"] })];
  const warned = (dlcs: string[]) => card(defs, "Bold", dlcs)?.warn;
  expect(warned(["Galactic Paragons"])).toEqual(["The game offers it only with Overlord"]);
  expect(warned([])).toEqual(["The game offers it only with Galactic Paragons and Overlord"]);
  expect(warned(["Overlord", "Galactic Paragons"])).toEqual([]);

  void useTraitPickerStore.getState().open({ key: "l", leader: leaderView({}), country: 0 });
  useGameDataStore.setState({ leaderTraits: new Map(defs.map((view) => [view.key, view])) });
  useFileSessionStore.setState({ meta: saveMeta({ required_dlcs: ["Overlord"] }) });
  const target = { key: "l", leader: leaderView({}), country: 0 };
  const listOf = () => hookHost(() => usePickerKind(TRAIT_PICKER, target)).render().rows;
  expect(listOf()?.map(({ facts }) => facts)).toEqual([
    ["The game offers it only with Galactic Paragons"],
  ]);
});

it("says on a species trait's row which of the species' own it clashes with", () => {
  const defs = [
    speciesTraitView("slow", "Slow Breeders", { cost: -1 }),
    speciesTraitView("dull", "Dull"),
    speciesTraitView("rapid", "Rapid Breeders", {
      cost: 2,
      opposites: ["trait_slow", "trait_dull"],
    }),
  ];
  const tags = (traits: string[]) =>
    speciesTraitPickRows(defs, speciesView({ traits }))
      .map(SPECIES_TRAIT_PICKER.item)
      .find(({ label }) => label === "Rapid Breeders")?.tags;
  expect(tags([])).toEqual(["2 points"]);
  expect(tags(["trait_slow"])).toEqual(["Excludes Slow Breeders", "2 points"]);
});

describe("a trait whose levels differ", () => {
  const APPRENTICE = "leader_trait_apprentice";
  const STUDY = [
    trait("apprentice", "Apprentice"),
    trait("master", "Master", { replaces: [APPRENTICE], classes: ["official"], source: "A mod" }),
    trait("linguist", "Linguist"),
    trait("apprentice_teacher", "Mentor"),
  ];
  const found = () =>
    listed(STUDY, []).map(({ title, items }) => [title, items.map(({ key }) => key)]);

  it.each([
    [
      "",
      [
        [
          "Scientist traits",
          [APPRENTICE, "leader_trait_linguist", "leader_trait_apprentice_teacher"],
        ],
      ],
    ],
    [
      "apprentice",
      [
        ["Scientist traits", [APPRENTICE]],
        ["Other matches", ["leader_trait_apprentice_teacher"]],
      ],
    ],
    ["official", [["Scientist traits", [APPRENTICE]]]],
  ])("stays in its place for the search %j, whichever level is picked", (query, expected) => {
    found();
    useTraitPickerStore.getState().setQuery(query);
    expect(found()).toEqual(expected);
    useTraitPickerStore.getState().setLevel(APPRENTICE, "leader_trait_master");
    expect(found()).toEqual(expected);
  });
});
