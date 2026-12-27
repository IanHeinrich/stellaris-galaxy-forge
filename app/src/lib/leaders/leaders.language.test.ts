import { afterEach, expect, it, vi } from "vitest";

vi.mock("../i18n/catalogue", async (original) => ({
  ...(await original<typeof import("../i18n/catalogue")>()),
  loadCatalogue: async (tag: string) =>
    tag === "en" ? null : new Map([["entity.leader.ranked_class", "{class} {rank}"]]),
}));

import { useLanguageStore } from "../../store/app/languageStore";
import { leaderTierView, leaderView } from "../../test/builders";
import { until } from "../../test/wait";
import { fits } from "../i18n/catalogue";
import { rankedClass } from "./leaders";

afterEach(() => useLanguageStore.getState().choose(null));

it("puts a rank after the class where the language does", async () => {
  expect(fits("entity.leader.ranked_class", "{class} {rank}")).toBe(true);
  const data = {
    ready: true,
    classes: new Map(),
    seats: new Map(),
    tiers: [leaderTierView("default", 1), leaderTierView("renowned", 2, { rank: "réputé" })],
  };
  const leader = leaderView({ class: "scientist", tier: "leader_tier_renowned" });
  expect(rankedClass(leader, data)).toBe("réputé Scientist");
  useLanguageStore.getState().choose("french");
  await until(() => expect(rankedClass(leader, data)).toBe("Scientist réputé"));
});
