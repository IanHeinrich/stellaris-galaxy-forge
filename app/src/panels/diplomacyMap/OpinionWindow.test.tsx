import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../useTextureUrl", () => ({
  useTextureUrl: () => undefined,
  useTextureFailed: () => false,
}));
vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import type { Standings } from "../../generated/Standings";
import { BANDS } from "../../lib/empires/standings";
import { each, useDiplomacyMapStore } from "../../store/empires/diplomacyMapStore";
import { countryNode, OPEN_RESULT } from "../../store/fixture";
import { holdPage } from "../../store/pages/pageFixture";
import { resetStores } from "../../store/storeFixture";
import { name } from "../../test/builders";
import { drawnBy } from "../../test/drawn";
import { shown } from "../../test/elements";
import { openWith } from "../../test/session";
import { DiplomacyMapCard } from "./MapCard";
import { OpinionWindow } from "./OpinionWindow";

const named = (id: number, called: string) =>
  countryNode({ id, name: name(called), name_key: called });
const STANDINGS: Standings = {
  empires: [1, 2, 3].map((country) => ({ country, kind: "empire" })),
  blocs: [{ head: { kind: "overlord", id: 2 }, countries: [1, 2], members: [] }],
  pairs: [
    {
      country: 1,
      other: 2,
      tie: "overlord",
      level: 766,
      relations: "excellent",
      pacts: [],
      at_war: false,
    },
    {
      country: 2,
      other: 3,
      level: -40,
      relations: "neutral",
      pacts: [],
      at_war: false,
      truce: { ends: "2309.07.10", after_war: true },
    },
  ],
};

beforeEach(async () => {
  resetStores();
  const diplomacy = useDiplomacyMapStore.getState();
  diplomacy.reset();
  diplomacy.showView("one");
  diplomacy.showInGraph("one", { bands: { neutral: true }, ties: { truce: true } });
  await openWith({
    ...OPEN_RESULT,
    galaxy: {
      ...OPEN_RESULT.galaxy,
      countries: [named(1, "Terran Union"), named(2, "Canaran Hegemony"), named(3, "Solarin Pact")],
    },
  });
  holdPage("standings", null, STANDINGS);
});

const markup = (page: React.ReactNode) => drawnBy(() => renderToStaticMarkup(page));
const drawn = (page: React.ReactNode) => shown(markup(page));

describe("the graph of one empire", () => {
  beforeEach(() => {
    useDiplomacyMapStore.getState().pick(2);
    useDiplomacyMapStore.getState().openGrid();
  });

  it("is what the window opens on, and keeps the relations of the others out", () => {
    const page = markup(<OpinionWindow />);
    expect(shown(page)).toContain("The closer an empire is to the middle");
    expect(page.match(/<path class="dip-line /g)).toHaveLength(2);
  });

  it("leaves out the empires nothing ticked ties to it", () => {
    useDiplomacyMapStore.getState().showInGraph("one", { bands: { neutral: false } });
    expect(drawn(<OpinionWindow />)).toContain("Solarin Pact");
    useDiplomacyMapStore.getState().showInGraph("one", { ties: { truce: false } });
    expect(drawn(<OpinionWindow />)).not.toContain("Solarin Pact");
  });
});

describe("the graph of all empires", () => {
  it("has the treaties without the opinions once those are hidden", () => {
    useDiplomacyMapStore.getState().openGrid();
    useDiplomacyMapStore.getState().showView("all");
    useDiplomacyMapStore
      .getState()
      .showInGraph("all", { bands: each(BANDS, false), ties: { truce: true } });
    const page = markup(<OpinionWindow />);
    expect(page).not.toContain('<path class="dip-line ');
    expect(page.match(/<path class="dip-line-tie/g)).toHaveLength(2);
  });
});

describe("the table", () => {
  beforeEach(() => useDiplomacyMapStore.getState().showView("table"));

  it("has the relations of the two in the square either way, beside what ties them", () => {
    useDiplomacyMapStore.getState().openGrid();
    const text = drawn(<OpinionWindow />);
    expect(text.match(/\+766/g)).toHaveLength(3);
    expect(text.match(/−40/g)).toHaveLength(2);
    expect(text).toContain("Canaran Hegemony and subjects");
    expect(text).toContain("On their own");
  });

  it("says which of the two is the subject", () => {
    useDiplomacyMapStore.getState().openGrid();
    // The overlord's row comes first, and its square with the subject is the one picked.
    expect(drawn(<OpinionWindow />)).toContain("Terran Union is a subject of Canaran Hegemony");
  });
});

describe("the map's card", () => {
  it("names the blocs, and the levels of relations once they are what it shows", () => {
    useDiplomacyMapStore.getState().show();
    expect(drawn(<DiplomacyMapCard />)).toContain("Canaran Hegemony and subjects");
    useDiplomacyMapStore.getState().show(1);
    const text = drawn(<DiplomacyMapCard />);
    expect(text).toContain("Selected empire");
    expect(text).toContain("Terrible");
  });
});
