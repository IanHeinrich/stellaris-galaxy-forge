import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../../useTextureUrl", () => ({
  useTextureUrl: () => undefined,
  useTextureFailed: () => false,
}));
vi.mock("react", async () => (await import("../../../../test/hookHost")).hostedReact("place"));
vi.mock("zustand", () => import("../../../../test/zustandSnapshot"));

import type { ComponentProps } from "react";
import { holdPage } from "../../../../store/pages/pageFixture";
import { usePageStore } from "../../../../store/pages/pageStore";
import { useGameDataStore } from "../../../../store/gameDataStore";
import { leaderTierView, leaderTraitView, leaderView, name } from "../../../../test/builders";
import { lastDrawn } from "../../../../test/drawn";
import { shown } from "../../../../test/elements";
import { openGroups } from "../../../../test/groups";
import { hookHost } from "../../../../test/hookHost";
import { FilterField } from "../../../parts";
import { LeadersBlock } from "./LeadersBlock";

const EMPIRE = 7;
const OTHERS = Array.from({ length: 20 }, (_, i) =>
  leaderView({ id: 100 + i, name: name(`HUM1_CHR_Other${i}`), class: "commander" }),
);
const RULER = leaderView({
  id: 1,
  name: name("HUM1_CHR_Linntyla"),
  class: "official",
  ruler: true,
});
const SCIENTIST = leaderView({ id: 2, posting: { kind: "army", id: 4, name: null } });
const ENVOY = leaderView({ id: 3, name: name("HUM1_CHR_Monnobaki"), class: "envoy" });

/** The empire with a renowned leader and two legendary ones past the first five. */
function ranked(): void {
  useGameDataStore.setState({
    leaderClasses: new Map(),
    leaderTiers: [
      leaderTierView("default", 1),
      leaderTierView("renowned", 2, { color: "#a382ff" }),
      leaderTierView("legendary", 3, { color: "#b2ec68" }),
    ],
  });
  const tiers = new Map([
    [0, "leader_tier_renowned"],
    [9, "leader_tier_renowned"],
    [10, "leader_tier_legendary"],
    [12, "leader_tier_legendary"],
  ]);
  const others = OTHERS.map((leader, i) => ({ ...leader, tier: tiers.get(i) ?? leader.tier }));
  holdPage("leaders", EMPIRE, [RULER, SCIENTIST, ...others, ENVOY]);
}

describe("an empire's leaders", () => {
  it("name the marked ones their button hides, the highest rank first", () => {
    ranked();
    const html = renderToStaticMarkup(<LeadersBlock country={EMPIRE} />);
    expect(shown(html)).toContain("Show 17 more, 2 legendary and 1 renowned");
    expect(html.match(/class="rank-mark"/g)).toHaveLength(1);
    expect(html).toMatch(/title="Renowned Paragon" style="color:#a382ff">Renowned Commander</);
    expect(shown(html)).toContain("Envoys 1");
  });

  it("show the traits the game data has, and an envoy's age in place of a level", () => {
    useGameDataStore.setState({
      leaderTraits: new Map([["leader_trait_spark", leaderTraitView("spark", "Spark of Genius")]]),
    });
    const traits = ["leader_trait_spark", "leader_trait_unknown"];
    holdPage("leaders", EMPIRE, [{ ...SCIENTIST, traits }, ENVOY]);
    openGroups("country.leaders.envoys");
    const html = renderToStaticMarkup(<LeadersBlock country={EMPIRE} />);
    expect(html.match(/<span class="leader-traits">.*?title="[^"]*"/)?.[0]).toMatch(
      /Spark of Genius/,
    );
    expect(shown(html)).toBe(
      "▾ Leaders · 2 Haghonon Scientist · Army Level 1 " +
        "▾ Envoys 1 Monnobaki Envoy · No posting Age 43 + Add leader…",
    );
  });
});

beforeEach(() => {
  usePageStore.getState().clear();
  holdPage("leaders", EMPIRE, [RULER, SCIENTIST, ...OTHERS, ENVOY]);
});

describe("the filter of an empire's leaders", () => {
  it.each([
    ["their name", " linn", "Linntyla"],
    ["their class", "SCIENTIST", "Haghonon"],
    ["their office", "ruler", "Linntyla"],
    ["their posting", "army", "Haghonon"],
    ["an envoy's name, outside the folded group", "monno", "Monnobaki"],
  ])("leaves the leaders who match by %s", (_, query, left) => {
    const host = hookHost(() => renderToStaticMarkup(<LeadersBlock country={EMPIRE} />));
    expect(shown(host.render())).toContain("Envoys 1");

    const filter = lastDrawn((el) => el.type === FilterField, "the filter");
    (filter as ComponentProps<typeof FilterField>).onChange(query);
    const html = host.render();
    expect(html.match(/class="ins-leader-level"/g)).toHaveLength(1);
    expect(shown(html)).toContain(left);
    expect(shown(html).includes("Level")).toBe(left !== "Monnobaki");
    expect(shown(html)).not.toContain("Envoys");
  });

  it("finds a rank, as their class is written", () => {
    ranked();
    const host = hookHost(() => renderToStaticMarkup(<LeadersBlock country={EMPIRE} />));
    host.render();
    const filter = lastDrawn((el) => el.type === FilterField, "the filter");
    (filter as ComponentProps<typeof FilterField>).onChange("legendary");
    expect(shown(host.render()).match(/Legendary Commander/g)).toHaveLength(2);
  });

  it("says so when none does", () => {
    const host = hookHost(() => renderToStaticMarkup(<LeadersBlock country={EMPIRE} />));
    host.render();
    const filter = lastDrawn((el) => el.type === FilterField, "the filter");
    (filter as ComponentProps<typeof FilterField>).onChange("nobody");
    expect(shown(host.render())).toContain("No leader matches");
  });
});
