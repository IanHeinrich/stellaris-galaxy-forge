import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, expect, it, vi } from "vitest";

vi.mock("../../../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("react", async () => (await import("../../../../test/hookHost")).hostedReact("place"));
vi.mock("zustand", () => import("../../../../test/zustandSnapshot"));

import type { ComponentProps } from "react";
import type { EmpireSpecies } from "../../../../generated/EmpireSpecies";
import { holdPage } from "../../../../store/pages/pageFixture";
import { usePageStore } from "../../../../store/pages/pageStore";
import { OPEN_RESULT } from "../../../../store/fixture";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useInspectorStore } from "../../../../store/inspectorStore";
import { empireSpecies, name, speciesTraitView } from "../../../../test/builders";
import { drawnButton, lastDrawn } from "../../../../test/drawn";
import { shown } from "../../../../test/elements";
import { hookHost } from "../../../../test/hookHost";
import { readyAs } from "../../../../test/session";
import { FilterField } from "../../../parts";
import { DrillRow } from "../../parts";
import { SpeciesBlock } from "./SpeciesBlock";

const EMPIRE = 7;

const has = (list: EmpireSpecies[]) => holdPage("empireSpecies", EMPIRE, list);
const block = () => hookHost(() => renderToStaticMarkup(<SpeciesBlock country={EMPIRE} />));

beforeEach(() => {
  usePageStore.getState().clear();
  useInspectorStore.setState({ groups: {} });
  useGameDataStore.setState({ speciesTraits: new Map() });
  readyAs(OPEN_RESULT);
});

it("lists an empire's species as read, the founder marked, and folds a long list", () => {
  has([
    empireSpecies({ id: 1, name: name("SPEC_Korinth"), pops: 12370, founder: true }),
    ...Array.from({ length: 10 }, (_, i) =>
      empireSpecies({
        id: 20 + i,
        name: name(`SPEC_Other${i}`),
        pops: 10 - i,
        founder: false,
      }),
    ),
  ]);
  const host = block();
  const text = shown(host.render());
  expect(text).toMatch(/^▾ Species · 11 Korinth Founder species 12,370 pops Other0 10 pops/);
  expect(text).toMatch(/Show 6 more$/);

  drawnButton("Show 6 more").onClick();
  expect(shown(host.render())).toMatch(/Other9 1 pop Show fewer$/);
  const row = lastDrawn(({ type }) => type === DrillRow, "the last row") as { onOpen(): void };
  row.onOpen();
  expect(useInspectorStore.getState().stack.at(-1)).toEqual({
    ref: { kind: "species", id: 29 },
    label: "Other9",
  });
});

const INTELLIGENT = "trait_intelligent";
const WEAK = "trait_weak";

/** Subspecies `id` of species 1, Korinth. */
const made = (id: number, pops: number, gained: string[], lost: string[] = []) =>
  empireSpecies({
    id,
    name: name("SPEC_Korinth"),
    pops,
    founder: false,
    base: { id: 1, name: name("SPEC_Korinth") },
    traits: ["trait_organic", ...gained],
    gained,
    lost,
  });
const KORINTH = empireSpecies({ id: 1, name: name("SPEC_Korinth"), pops: 3, founder: false });

it("gives a species and its subspecies one row, which opens them by the traits they changed", () => {
  has([
    empireSpecies({ id: 8, name: name("SPEC_Zenak"), pops: 2 }),
    KORINTH,
    made(20, 40, [INTELLIGENT], [WEAK]),
    made(21, 5, [INTELLIGENT], [WEAK]),
    made(22, 50, []),
    made(23, 30, [WEAK, INTELLIGENT]),
    made(24, 30, [INTELLIGENT, WEAK]),
  ]);
  const host = block();
  expect(shown(host.render())).toBe(
    "▾ Species · 2 7 with subspecies Zenak Founder species 2 pops " +
      "▸ Korinth 5 subspecies 158 pops",
  );

  const rows = () =>
    lastDrawn(({ props }) => props.expanded !== undefined, "a row that folds") as {
      onOpen(): void;
    };
  rows().onOpen();
  expect(shown(host.render()).split("158 pops ")[1]).toBe(
    "▸ Korinth +Weak +Intelligent · 2 subspecies 60 pops " +
      "Korinth Same traits as the base species 50 pops " +
      "▸ Korinth +Intelligent −Weak · 2 subspecies 45 pops " +
      "Korinth Base species 3 pops",
  );

  rows().onOpen();
  expect(shown(host.render())).toContain("45 pops Korinth #20 40 pops Korinth #21 5 pops Korinth");
});

it("names a family by the species it comes from, though the empire has no pops of it", () => {
  has([{ ...made(20, 4, [INTELLIGENT]), name: name("SPEC_Mutatis") }]);
  expect(shown(block().render())).toBe("▾ Species · 1 Mutatis +Intelligent 4 pops");

  has([20, 21].map((id) => ({ ...made(id, 4, [INTELLIGENT]), name: name("SPEC_Mutatis") })));
  expect(shown(block().render())).toBe(
    "▾ Species · 1 2 with subspecies ▸ Korinth 2 subspecies 8 pops",
  );
});

it("lists the traits of species whose base the save doesn't hold, apart where they differ", () => {
  const lost = { id: 1, name: name("") };
  has([
    { ...made(20, 9, []), base: lost, traits: [WEAK] },
    { ...made(21, 5, []), base: lost, traits: [INTELLIGENT, WEAK] },
    { ...made(22, 4, []), base: lost, traits: [WEAK, INTELLIGENT] },
  ]);
  const host = block();
  host.render();
  const row = lastDrawn(({ props }) => props.expanded !== undefined, "the family");
  (row as { onOpen(): void }).onOpen();
  expect(shown(host.render())).toBe(
    "▾ Species · 1 3 with subspecies ▾ Korinth 3 subspecies 18 pops " +
      "Korinth Weak 9 pops ▸ Korinth Intelligent, Weak · 2 subspecies 9 pops",
  );
});

it("tells rows apart by the names they show", () => {
  has([
    { ...made(20, 9, [INTELLIGENT]), name: name("SPEC_Zenak") },
    empireSpecies({ id: 8, name: name("SPEC_Zenak"), pops: 2, founder: false }),
    empireSpecies({ id: 9, name: name("SPEC_Korinth"), pops: 1, founder: false }),
  ]);
  expect(shown(block().render())).toBe(
    "▾ Species · 3 Zenak #20 +Intelligent 9 pops Zenak #8 2 pops Korinth 1 pop",
  );
});

it("filters by a trait of any version, by the name the game gives it", () => {
  useGameDataStore.setState({
    speciesTraits: new Map([[INTELLIGENT, speciesTraitView("intelligent", "Clever")]]),
  });
  const others = Array.from({ length: 10 }, (_, i) =>
    empireSpecies({ id: 30 + i, name: name(`SPEC_Other${i}`), pops: 90, founder: false }),
  );
  has([...others, KORINTH, made(20, 4, [INTELLIGENT])]);
  const host = block();
  host.render();
  const filter = lastDrawn((el) => el.type === FilterField, "the filter");
  (filter as ComponentProps<typeof FilterField>).onChange("clever");
  expect(shown(host.render())).toBe(
    "▾ Species · 11 12 with subspecies ▸ Korinth 1 subspecies 7 pops",
  );
});

it("tells families of one name apart by id, and draws nothing for an empire without any", () => {
  has([
    empireSpecies({ id: 1, name: name("SPEC_Korinth"), pops: 0, founder: true }),
    empireSpecies({ id: 469, name: name("SPEC_Korinth"), pops: 5, founder: false }),
    empireSpecies({ id: 8, name: name("SPEC_Zenak"), pops: 2, founder: false }),
  ]);
  expect(shown(block().render())).toBe(
    "▾ Species · 3 Korinth #1 Founder species 0 pops Korinth #469 5 pops Zenak 2 pops",
  );
  has([]);
  expect(block().render()).toBe("");
});
