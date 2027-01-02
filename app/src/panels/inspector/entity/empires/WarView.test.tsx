import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../../../test/zustandSnapshot"));

import type { FederationView as FederationData } from "../../../../generated/FederationView";
import type { Powers } from "../../../../generated/Powers";
import type { WarGoalRules } from "../../../../generated/WarGoalRules";
import type { WarSideView } from "../../../../generated/WarSideView";
import type { WarView as WarData } from "../../../../generated/WarView";
import { t } from "../../../../lib/i18n";
import { bindStores } from "../../../../store/bindStores";
import { federationEntry, warEntry } from "../../../../store/empires/powerPages";
import { pagesSettled } from "../../../../store/pages/pageFixture";
import { usePageStore } from "../../../../store/pages/pageStore";
import { armSession, resetStores } from "../../../../store/storeFixture";
import { mockedIpc } from "../../../../test/ipc";
import { PowersSection } from "../../galaxy/PowersSection";
import { FederationView } from "./FederationView";
import { WarView } from "./WarView";

bindStores();

const PLAIN: WarGoalRules = {
  total_war: false,
  no_peace: false,
  runs_at_end: false,
  can_end: true,
};

function side(over: Partial<WarSideView> = {}): WarSideView {
  return {
    leader: 1,
    members: [1],
    exhaustion: 0.4,
    colonies: 30,
    occupied: 28,
    held: [],
    ...over,
  };
}

function war(rules: WarGoalRules | undefined, over: Partial<WarData> = {}): WarData {
  return {
    id: 9,
    name: "The Long War",
    since: "2390.06.12",
    attackers: side({ goal: { name: "Subjugation", rules } }),
    defenders: side({ leader: 2, members: [2, 3] }),
    ...over,
  };
}

const colonies = (n: number) =>
  Array.from({ length: n }, (_, i) => ({ planet: 100 + i, name: `Colony ${i}`, owner: 2 }));

async function page(value: WarData): Promise<string> {
  mockedIpc.getWar.mockResolvedValueOnce(value);
  usePageStore.getState().clear();
  usePageStore.getState().request("war", value.id);
  await pagesSettled();
  return renderToStaticMarkup(<WarView entry={warEntry(value.id, "War")} />);
}

beforeEach(() => {
  resetStores();
  armSession();
});

describe("a war's page", () => {
  it("names the goal and the colonies the defenders still hold, the first eight of many", async () => {
    const html = await page(war(PLAIN, { defenders: side({ held: colonies(10) }) }));
    expect(html).toContain(t("diplomacy.war.goal_wanted", { goal: "Subjugation" }).split("'")[0]);
    expect(html).toContain(t("diplomacy.war.still_held", { n: 10 }));
    expect(html).toContain("Colony 7");
    expect(html).not.toContain("Colony 8");
    expect(html).toContain(t("inspector.list.show_more", { count: "2" }));
  });

  it("says so when every colony is occupied", async () => {
    expect(await page(war(undefined))).toContain(t("diplomacy.war.all_occupied"));
  });

  it("says what a total war and one without peace are, and lists no colonies there", async () => {
    const held = { defenders: side({ held: colonies(2) }) };
    const total = await page(war({ ...PLAIN, total_war: true }, held));
    expect(total).toContain(t("diplomacy.war.total"));
    expect(total).not.toContain("Colony 0");
    // The crisis war is a total war too, and that it has no peace matters more.
    const none = await page(war({ ...PLAIN, total_war: true, no_peace: true }, held));
    expect(none).toContain(t("diplomacy.war.no_peace"));
  });
});

it("a war can be ended and left by those its leaders called in, unless it is a kind not tried", async () => {
  const html = await page(war(PLAIN));
  expect(html).toContain(t("diplomacy.war.end.button"));
  // Of the three in it, two lead a side.
  expect(html.match(/class="row-remove/g)).toHaveLength(1);
  const refused = await page(war({ ...PLAIN, no_peace: true, can_end: false }));
  expect(refused).toContain(t("diplomacy.war.end.cannot"));
  expect(refused).not.toContain("row-remove");
});

it("a federation's page lists its president and members", async () => {
  const federation: FederationData = {
    id: 4,
    name: "League of Star Nations",
    kind: "Galactic Union",
    president: 1,
    members: [1, 2],
    associates: [],
    level: 3,
    experience: 1200.4,
    cohesion: 100,
  };
  mockedIpc.getFederation.mockResolvedValueOnce(federation);
  usePageStore.getState().request("federation", 4);
  await pagesSettled();
  const html = renderToStaticMarkup(<FederationView entry={federationEntry(4, "Federation")} />);
  expect(html).toContain("League of Star Nations");
  // The field's label, and the role beside the member who is president.
  expect(html.split(`>${t("diplomacy.pages.president")}<`)).toHaveLength(3);
  expect(html).not.toContain(t("diplomacy.federation.associates"));
});

it("a fallen empire has no button to leave its federation", async () => {
  mockedIpc.getFederation.mockResolvedValueOnce({
    id: 4,
    name: "League",
    kind: "Galactic Union",
    president: 1,
    members: [1, 2, 3, 4],
    associates: [],
    level: 3,
    experience: 0,
    cohesion: 100,
  });
  mockedIpc.getStandings.mockResolvedValueOnce({
    empires: [
      { country: 1, kind: "empire" },
      { country: 2, kind: "fallen" },
      { country: 3, kind: "awakened" },
      { country: 4, kind: "empire" },
    ],
    blocs: [],
    pairs: [],
  });
  usePageStore.getState().request("federation", 4);
  usePageStore.getState().request("standings", null);
  await pagesSettled();
  const html = renderToStaticMarkup(<FederationView entry={federationEntry(4, "Federation")} />);
  const [before] = t("diplomacy.federation.leave", { name: "|" }).split("|");
  expect(html.split(`aria-label="${before}`)).toHaveLength(2);
});

it("the Galaxy page lists wars, federations and fallen empires, and leaves out an empty list", async () => {
  const powers: Powers = {
    wars: [{ id: 9, name: "", attackers: [1], defenders: [2] }],
    federations: [],
    fallen: [{ country: 5, awake: false }],
  };
  mockedIpc.getPowers.mockResolvedValueOnce(powers);
  usePageStore.getState().request("powers", null);
  await pagesSettled();
  const html = renderToStaticMarkup(<PowersSection />);
  expect(html).toContain(t("diplomacy.war.unnamed_page"));
  expect(html).toContain(t("diplomacy.pages.asleep"));
  expect(html).not.toContain(t("diplomacy.pages.federations"));
});

it.each([
  ["none", "diplomacy.heaven.open"],
  ["coming", "diplomacy.heaven.coming"],
] as const)("under the fallen empires, a War in Heaven at stage %s", async (stage, shown) => {
  mockedIpc.getPowers.mockResolvedValueOnce({
    wars: [],
    federations: [],
    fallen: [{ country: 5, awake: false }],
  });
  mockedIpc.getWarInHeaven.mockResolvedValueOnce({ stage, dlc: true, fallen: [] });
  usePageStore.getState().request("powers", null);
  usePageStore.getState().request("warInHeaven", null);
  await pagesSettled();
  expect(renderToStaticMarkup(<PowersSection />)).toContain(t(shown));
});
