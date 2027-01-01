import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { countryNode, OPEN_RESULT } from "../../../../store/fixture";

vi.mock("../../../useTextureUrl", () => ({
  useTextureUrl: (keys: string[]) => keys[0],
  useTextureFailed: () => false,
}));
vi.mock("zustand", () => import("../../../../test/zustandSnapshot"));

import type { LeaderView } from "../../../../generated/LeaderView";
import { SAVE_CAPABILITIES } from "../../../../lib/capabilities";
import { bindStores } from "../../../../store/bindStores";
import { useFileSessionStore } from "../../../../store/fileSessionStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { leaderEntry, useInspectorStore } from "../../../../store/inspectorStore";
import { pagesSettled } from "../../../../store/pages/pageFixture";
import { usePageStore } from "../../../../store/pages/pageStore";
import { armSession, resetStores } from "../../../../store/storeFixture";
import { leaderTierView, leaderTraitView, leaderView } from "../../../../test/builders/leaders";
import { drawnBy, drawnField } from "../../../../test/drawn";
import { shown } from "../../../../test/elements";
import { mockedIpc } from "../../../../test/ipc";
import { openWith } from "../../../../test/session";
import { until } from "../../../../test/wait";
import { PickerField, ToggleField } from "../../../EditField";
import { Inspector } from "../../Inspector";

bindStores();

const EMPIRE = countryNode({ name: { key: "Test Empire", literal: true, variables: [] } });
const RESILIENT = leaderTraitView("resilient", "Resilient");
const COUNCILLOR = leaderView({ id: 2, tier: "leader_tier_renowned" });

/** Lands `leaders` as the empire's. */
async function reads(leaders: LeaderView[]): Promise<void> {
  mockedIpc.getLeaders.mockResolvedValueOnce(leaders);
  usePageStore.getState().request("leaders", EMPIRE.id);
  await pagesSettled();
}

function pageOf(id: number): string {
  useInspectorStore.setState({
    stack: [leaderEntry(EMPIRE.id, id, "as opened")],
    tab: "overview",
  });
  return drawnBy(() => renderToStaticMarkup(<Inspector />));
}

beforeEach(async () => {
  resetStores();
  armSession();
  await openWith(OPEN_RESULT, { galaxy: { countries: [EMPIRE] } });
  useGameDataStore.setState({
    status: "ready",
    leaderTraits: new Map([[RESILIENT.key, RESILIENT]]),
    leaderTiers: [
      leaderTierView("default", 1, { name: "Common" }),
      leaderTierView("renowned", 2, { color: "#a382ff" }),
      leaderTierView("legendary", 3, { outside_limit: true }),
    ],
  });
});

describe("a leader's rarity and immortality", () => {
  it("changes the rarity and the immortality, each in one op", async () => {
    await reads([COUNCILLOR]);
    pageOf(COUNCILLOR.id);
    const rarity = drawnField(PickerField, "Rarity");
    expect(rarity.items.map(({ label }) => label)).toEqual(["Ordinary", "Renowned", "Legendary"]);
    expect(rarity.items.map(({ note }) => note)).toEqual([
      undefined,
      undefined,
      "not in the leader limit",
    ]);
    expect(rarity.current.label).toBe("Renowned");
    rarity.onPick("leader_tier_renowned");
    rarity.onPick("leader_tier_default");
    const immortal = drawnField(ToggleField, "Immortal");
    expect(immortal.checked).toBe(false);
    immortal.onChange(true);
    await until(() => expect(mockedIpc.applyOp).toHaveBeenCalledTimes(2));
    expect(mockedIpc.applyOp.mock.calls.map(([op]) => op)).toEqual([
      { type: "SetLeaderTier", leader: 2, tier: "leader_tier_default" },
      { type: "SetLeaderImmortal", leader: 2, immortal: true },
    ]);
  });

  it("names the trait that makes a leader immortal in place of the checkbox", async () => {
    await reads([{ ...COUNCILLOR, immortal_trait: "leader_trait_resilient" }]);
    const text = shown(pageOf(COUNCILLOR.id));
    expect(text).toContain("Immortal because of the trait Resilient.");
    expect(() => drawnField(ToggleField, "Immortal")).toThrow();
  });

  it("has neither where the save takes no such edit, and no rarity for an envoy", async () => {
    await reads([COUNCILLOR, leaderView({ id: 9, class: "envoy" })]);
    expect(shown(pageOf(9))).not.toContain("Rarity");
    useFileSessionStore.setState({
      capabilities: { ...SAVE_CAPABILITIES, leader_traits: false },
    });
    const text = shown(pageOf(COUNCILLOR.id));
    expect(text).not.toContain("Rarity");
    expect(text).not.toContain("Immortal");
  });

  it("keeps a rarity the install lacks in the list, and has none to choose without one", async () => {
    await reads([leaderView({ id: 5, tier: "leader_tier_gone" })]);
    pageOf(5);
    expect(drawnField(PickerField, "Rarity").items).toHaveLength(4);
    useGameDataStore.setState({ leaderTiers: [] });
    const text = shown(pageOf(5));
    expect(text).not.toContain("Rarity");
    expect(text).toContain("Immortal");
  });
});
