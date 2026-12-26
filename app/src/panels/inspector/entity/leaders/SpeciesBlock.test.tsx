import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, expect, it, vi } from "vitest";

vi.mock("react", async () => (await import("../../../../test/hookHost")).hostedReact());
vi.mock("zustand", () => import("../../../../test/zustandSnapshot"));

import type { EmpireSpecies } from "../../../../generated/EmpireSpecies";
import { holdPage } from "../../../../store/pages/pageFixture";
import { usePageStore } from "../../../../store/pages/pageStore";
import { OPEN_RESULT } from "../../../../store/fixture";
import { useInspectorStore } from "../../../../store/inspectorStore";
import { empireSpecies, name } from "../../../../test/builders";
import { drawnButton, lastDrawn } from "../../../../test/drawn";
import { shown } from "../../../../test/elements";
import { hookHost } from "../../../../test/hookHost";
import { readyAs } from "../../../../test/session";
import { DrillRow } from "../../parts";
import { SpeciesBlock } from "./SpeciesBlock";

const EMPIRE = 7;

const has = (list: EmpireSpecies[]) => holdPage("empireSpecies", EMPIRE, list);
const block = () => hookHost(() => renderToStaticMarkup(<SpeciesBlock country={EMPIRE} />));

beforeEach(() => {
  usePageStore.getState().clear();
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
  expect(text).toMatch(/^Species · 11 Korinth Founder species 12,370 pops Other0 10 pops/);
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

it("tells species of one name apart by id, and draws nothing for an empire without any", () => {
  has([
    empireSpecies({ id: 1, name: name("SPEC_Korinth"), pops: 0, founder: true }),
    empireSpecies({ id: 469, name: name("SPEC_Korinth"), pops: 5, founder: false }),
    empireSpecies({ id: 8, name: name("SPEC_Zenak"), pops: 2, founder: false }),
  ]);
  expect(shown(block().render())).toBe(
    "Species · 3 Korinth #1 Founder species 0 pops Korinth #469 5 pops Zenak 2 pops",
  );
  has([]);
  expect(block().render()).toBe("");
});
