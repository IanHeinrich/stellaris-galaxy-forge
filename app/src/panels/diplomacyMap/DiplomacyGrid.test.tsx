import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../useTextureUrl", () => ({
  useTextureUrl: () => undefined,
  useTextureFailed: () => false,
}));
vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import type { Standings } from "../../generated/Standings";
import { useDiplomacyMapStore } from "../../store/empires/diplomacyMapStore";
import { countryNode, OPEN_RESULT } from "../../store/fixture";
import { holdPage } from "../../store/pages/pageFixture";
import { resetStores } from "../../store/storeFixture";
import { name } from "../../test/builders";
import { drawnBy } from "../../test/drawn";
import { shown } from "../../test/elements";
import { openWith } from "../../test/session";
import { DiplomacyGrid } from "./DiplomacyGrid";
import { DiplomacyMapCard } from "./MapCard";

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
  useDiplomacyMapStore.getState().reset();
  await openWith({
    ...OPEN_RESULT,
    galaxy: {
      ...OPEN_RESULT.galaxy,
      countries: [named(1, "Terran Union"), named(2, "Canaran Hegemony"), named(3, "Solarin Pact")],
    },
  });
  holdPage("standings", null, STANDINGS);
});

const drawn = (page: React.ReactNode) => shown(drawnBy(() => renderToStaticMarkup(page)));

describe("the grid", () => {
  it("has the relations below the line and the ties above it", () => {
    useDiplomacyMapStore.getState().openGrid();
    const text = drawn(<DiplomacyGrid />);
    expect(text).toContain("+766");
    expect(text).toContain("−40");
    // The overlord comes first, so its column is the subject's.
    expect(text).toContain("Subject");
    expect(text).toContain("Truce 2309");
    expect(text).toContain("Canaran Hegemony and subjects");
    expect(text).toContain("On their own");
  });
});

describe("the map's card", () => {
  it("names the blocs, and the levels of relations once they are what it shows", () => {
    useDiplomacyMapStore.getState().show();
    expect(drawn(<DiplomacyMapCard />)).toContain("Canaran Hegemony and subjects");
    useDiplomacyMapStore.getState().show(1);
    const text = drawn(<DiplomacyMapCard />);
    expect(text).toContain("The empire picked");
    expect(text).toContain("Terrible");
  });
});
