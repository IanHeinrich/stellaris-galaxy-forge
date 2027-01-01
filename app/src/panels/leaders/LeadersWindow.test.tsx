import type { ReactNode } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../useTextureUrl", () => ({
  useTextureUrl: () => undefined,
  useTextureFailed: () => false,
}));
// Its effects work on a page's elements, and its own tests hold them.
vi.mock("../Dialog", () => ({ Dialog: ({ children }: { children: ReactNode }) => children }));
vi.mock("zustand", () => import("../../test/zustandSnapshot"));
vi.mock("react", async () => (await import("../../test/hookHost")).hostedReact("place"));

import { SAVE_CAPABILITIES } from "../../lib/capabilities";
import { useFileSessionStore } from "../../store/fileSessionStore";
import { countryNode, OPEN_RESULT } from "../../store/fixture";
import { useGameDataStore } from "../../store/gameDataStore";
import { useInspectorStore } from "../../store/inspectorStore";
import { useLeadersStore } from "../../store/leaders/leadersStore";
import { holdPage, refusePage } from "../../store/pages/pageFixture";
import { usePageStore } from "../../store/pages/pageStore";
import { armSession, resetStores } from "../../store/storeFixture";
import { leaderTierView, leaderView, name } from "../../test/builders";
import { drawnBy, drawnButton, drawnField, lastDrawn } from "../../test/drawn";
import { shown } from "../../test/elements";
import { hookHost } from "../../test/hookHost";
import { openWith } from "../../test/session";
import { TextField } from "../EditField";
import { LeadersWindow } from "./LeadersWindow";

const EMPIRE = countryNode();
const RULER = leaderView({
  id: 1,
  name: name("HUM1_CHR_Linntyla"),
  class: "official",
  ruler: true,
});
const ENVOY = leaderView({ id: 3, name: name("HUM1_CHR_Monnobaki"), class: "envoy" });
const SCIENTIST = leaderView({
  id: 2,
  level: 7,
  tier: "leader_tier_renowned",
  posting: { kind: "army", id: 4, name: null },
});
const ADA = leaderView({ id: 4, name: name("HUM1_CHR_Ada"), class: "commander" });

const window = () => hookHost(() => renderToStaticMarkup(<LeadersWindow />));
let host = window();
const drawHtml = () => drawnBy(() => host.render());
const draw = () => shown(drawHtml());

/** The tiles on the wall, each as its text, the chosen one's after a star. */
const wall = () =>
  [...drawHtml().matchAll(/<button[^>]*role="option"[^>]*>.*?<\/button>/g)].map(
    ([tile]) => (tile.includes('aria-selected="true"') ? "* " : "") + shown(tile),
  );

function search(query: string): void {
  draw();
  const box = lastDrawn(
    ({ props }) => typeof props.onQuery === "function" && props.query !== undefined,
    "the search",
  );
  (box.onQuery as (query: string) => void)(query);
}

beforeEach(async () => {
  resetStores();
  armSession();
  usePageStore.getState().clear();
  await openWith(OPEN_RESULT, { galaxy: { countries: [EMPIRE] } });
  useGameDataStore.setState({
    status: "ready",
    leaderTiers: [
      leaderTierView("default", 1),
      leaderTierView("renowned", 2, { color: "#a382ff" }),
    ],
  });
  host = window();
  holdPage("leaders", EMPIRE.id, [RULER, ENVOY, SCIENTIST]);
  useLeadersStore.getState().open(EMPIRE.id);
});

describe("the leaders window", () => {
  it("shows each leader's name, level and role, envoys last, with a line for a rarity", () => {
    expect(draw()).toContain("Leaders of Test Empire");
    expect(wall()).toEqual(["* 1 Linntyla Ruler", "7 Haghonon", "Monnobaki"]);
    expect(drawHtml().match(/class="leader-line"[^>]*background:#a382ff/g)).toHaveLength(1);
  });

  it("puts the council first, in a part of its own, with the icon of each seat", () => {
    const seats = [
      {
        key: "councilor_defense",
        name: "Minister of Defense",
        icon: "sprite:defense",
        source: null,
      },
    ];
    useGameDataStore.setState({ councilPositions: new Map(seats.map((seat) => [seat.key, seat])) });
    const minister = { ...SCIENTIST, council_seat: "councilor_defense" };
    holdPage("leaders", EMPIRE.id, [ENVOY, ADA, minister, RULER]);
    const html = drawHtml();
    expect(wall()).toEqual(["* 7 Haghonon", "1 Linntyla", "1 Ada", "Monnobaki"]);
    expect(shown(html)).toMatch(/Council 7 Haghonon.*Linntyla Other leaders 1 Ada/);
    expect(html).toMatch(/class="leader-seat" title="Minister of Defense"/);
    expect(html).toMatch(/class="leader-seat" title="Ruler"/);
    drawnButton("Envoy 1").onClick();
    expect(draw()).not.toContain("Council ");
  });

  it("marks where a leader is posted on the portrait, and names it for the chosen one", () => {
    const posts = /class="leader-post" title="([^"]*)"/g;
    expect([...drawHtml().matchAll(posts)].map(([, where]) => where)).toEqual(["Army"]);
    expect(drawHtml()).not.toContain('title="Posting"');
    useLeadersStore.getState().open(EMPIRE.id);
    drawnButton("Scientist 1").onClick();
    expect(drawHtml()).toMatch(/<span title="Posting">.*?Army<\/span>/);
  });

  it("edits the chosen leader beside the wall", () => {
    const tile = () =>
      lastDrawn(
        ({ type, props }) => type === "button" && props["aria-selected"] === false,
        "a tile",
      );
    draw();
    expect(drawnField(TextField, "Name").value).toBe("Linntyla");
    (tile().onClick as () => void)();
    expect(wall()[2]).toBe("* Monnobaki");
    expect(drawnField(TextField, "Name").value).toBe("Monnobaki");
    expect(() => drawnField(TextField, "Level")).toThrow();
  });

  it("leaves one class, until it has nobody left", () => {
    expect(draw()).toContain("All 3 Official 1 Scientist 1 Envoy 1");
    drawnButton("Scientist 1").onClick();
    expect(wall()).toEqual(["* 7 Haghonon"]);
    holdPage("leaders", EMPIRE.id, [RULER, ENVOY]);
    expect(wall()).toHaveLength(2);
  });

  it.each([
    ["their name", " linn", "Linntyla"],
    ["their class and rarity", "renowned scien", "Haghonon"],
    ["their office", "ruler", "Linntyla"],
    ["their posting", "army", "Haghonon"],
  ])("finds a leader by %s", (_, query, left) => {
    search(query);
    expect(wall()).toEqual([expect.stringContaining(left)]);
  });

  it("says so when the search finds nobody", () => {
    search("nobody");
    expect(draw()).toContain("No leader matches");
  });

  it("chooses a leader who joins", () => {
    draw();
    holdPage("leaders", EMPIRE.id, [RULER, ENVOY, SCIENTIST, ADA]);
    draw();
    expect(wall()).toContain(`* ${ADA.level} Ada`);
  });

  it("opens the chosen leader's page, whose arrows go through the wall", () => {
    draw();
    drawnButton("Open their page").onClick();
    expect(useLeadersStore.getState().country).toBeNull();
    expect(useInspectorStore.getState().stack.slice(-2)).toMatchObject([
      { ref: { kind: "country", id: EMPIRE.id } },
      { ref: { kind: "leader", country: EMPIRE.id, id: RULER.id }, order: [1, 2, 3] },
    ]);
  });

  it("has no Add leader where the save takes none", () => {
    expect(draw()).toContain("+ Add leader…");
    useFileSessionStore.setState({ capabilities: { ...SAVE_CAPABILITIES, leader_roster: false } });
    expect(draw()).not.toContain("Add leader");
  });

  it("says why they could not be read, with a way to read them again", () => {
    usePageStore.getState().clear();
    refusePage("leaders", EMPIRE.id, "disk full");
    expect(draw()).toContain("This empire's leaders could not be read: disk full Try again");
  });
});
