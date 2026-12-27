import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, expect, it, vi } from "vitest";
import { countryNode, OPEN_RESULT } from "../../../../store/fixture";

vi.mock("../../../useTextureUrl", () => ({
  useTextureUrl: (keys: string[]) => keys[0],
  useTextureFailed: () => false,
}));
vi.mock("zustand", () => import("../../../../test/zustandSnapshot"));

import type { ParagonChoice } from "../../../../generated/ParagonChoice";
import { bindStores } from "../../../../store/bindStores";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { useLeaderPickerStore } from "../../../../store/leaders/leaderPickerStore";
import { armSession, resetStores } from "../../../../store/storeFixture";
import { leaderTierView, leaderTraitView, leaderView, name } from "../../../../test/builders";
import { shown } from "../../../../test/elements";
import { mockedIpc } from "../../../../test/ipc";
import { PickerWindows } from "../../../../test/pickerWindows";
import { openWith } from "../../../../test/session";
import { until } from "../../../../test/wait";
import { windowGroups, windowList } from "../../../../test/windowText";

bindStores();

const EMPIRE = 1;

/** A paragon of `tier`, a scientist who can be added. */
const paragon = (label: string, tier: string): ParagonChoice => ({
  key: `NAME_${label}`,
  name: label,
  source: "More Paragons",
  version: {
    class: "scientist",
    tier: `leader_tier_${tier}`,
    portrait: "face",
    description: `${label}'s story.`,
    catch_phrase: null,
    hints: { flags: [] },
    offer: {
      kind: "add",
      paragon: {
        class: "scientist",
        tier: `leader_tier_${tier}`,
        portrait: "face",
        name: name(label),
        age: 61,
        level: 4,
        traits: ["leader_trait_bright"],
        species: { kind: "new", class: "HUM" },
        immortal: false,
        event_leader: false,
        hide_age: false,
      },
      story: "not_started",
      minds_ethics: true,
      left_out: [],
      does_more: false,
      rolls_traits: false,
    },
  },
  face: `portrait:${label}`,
  state: { kind: "absent" },
});

const draw = () => renderToStaticMarkup(<PickerWindows />);
const rows = () =>
  [...windowList(draw()).matchAll(/(Hox|Keides|Zulyn|Oskel) /g)].map(([, label]) => label);
const details = () =>
  draw().split('<div class="browse-detail browse-card">')[1].split('<div class="browse-foot')[0];
const { setChip, setQuery } = useLeaderPickerStore.getState();

beforeEach(async () => {
  resetStores();
  armSession();
  mockedIpc.getLeaderCandidates.mockResolvedValue({
    leaders: [leaderView({ id: 20, name: name("Oskel"), level: 2, age: 38 })],
    rolled: null,
  });
  mockedIpc.getParagons.mockResolvedValue([
    paragon("Hox", "renowned"),
    paragon("Keides", "legendary"),
    paragon("Zulyn", "default"),
  ]);
  await openWith(OPEN_RESULT, {
    galaxy: { countries: [countryNode({ id: EMPIRE, name: name("Home"), name_key: "Home" })] },
  });
  useGameDataStore.setState({
    status: "ready",
    leaderTiers: [
      leaderTierView("default", 1),
      leaderTierView("renowned", 2, { color: "#a382ff" }),
      leaderTierView("legendary", 3, { color: "#b2ec68" }),
    ],
    leaderTraits: new Map([["leader_trait_bright", leaderTraitView("bright", "Bright")]]),
  });
  await useLeaderPickerStore.getState().open({ key: "leaders:1", country: EMPIRE, edits: 0 });
  await until(() => expect(useLeaderPickerStore.getState().paragons.kind).toBe("ready"));
});

it("marks a paragon with the game's stripe and word for their rank, on the row and in the details", () => {
  setQuery("keides");
  const [list, detail] = [draw().split('<div class="browse-detail')[0], details()];
  for (const html of [list, detail]) {
    expect(html).toContain(
      '<span class="rank-mark" style="--rank:#b2ec68"><span><img src="sprite:rank#3"',
    );
    expect(html).toContain('style="color:#b2ec68">Legendary Scientist</span>');
  }
  setQuery("zulyn");
  expect(draw()).not.toContain("rank-mark");
});

it("lists the ranks under Paragons, the highest first, and finds a paragon by them", () => {
  const groups = windowGroups(draw());
  expect(groups.slice(-3)).toEqual(["All paragons", "Legendary", "Renowned"]);
  setChip("rank:leader_tier_legendary");
  expect(rows()).toEqual(["Keides"]);
  setChip("Paragons");
  expect(rows()).toEqual(["Hox", "Keides", "Zulyn"]);
  setChip("All");
  for (const [query, found] of [
    ["legendary", ["Keides"]],
    ["renowned", ["Hox"]],
    ["paragon", ["Hox", "Keides", "Zulyn"]],
  ] as const) {
    setQuery(query);
    expect(rows(), query).toEqual(found);
  }
});

it("says who they are, then their traits, then all there is to know in one place", () => {
  setQuery("hox");
  expect(shown(details())).toBe(
    "Hox Renowned Scientist · Level 4 · age 61 · More Paragons Traits Bright " +
      "Their story won't start May lose heart or leave if the empire's ethics change Hox's story.",
  );
  const row = draw().split('<div class="browse-list"')[1];
  expect(row.indexOf('class="dp-parts"')).toBeLessThan(row.indexOf("Their story won"));
});
