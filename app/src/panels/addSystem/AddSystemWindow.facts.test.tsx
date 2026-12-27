import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../useTextureUrl", () => ({ useTextureUrl: () => undefined }));
vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import type { PlacedSystem } from "../../generated/PlacedSystem";
import type { PlanetSummary } from "../../generated/PlanetSummary";
import { bindStores } from "../../store/bindStores";
import { SCENARIO_RESULT } from "../../store/fixture";
import { useGameDataStore } from "../../store/gameDataStore";
import {
  name,
  placedNode,
  planetClassView,
  planetSummary,
  systemDetails,
} from "../../test/builders";
import { drawnButton } from "../../test/drawn";
import { shown } from "../../test/elements";
import { mockedIpc } from "../../test/ipc";
import { openWith } from "../../test/session";
import { until } from "../../test/wait";
import {
  layout,
  METAL,
  openPicker,
  openSave,
  picker,
  RATLINGS,
  RATLINGS_KEY,
  REFUSED,
  render,
  SOL,
} from "./windowFixture";

bindStores();

beforeEach(openSave);

const body = (id: number, called: string, over: Partial<PlanetSummary> = {}) =>
  planetSummary({
    id,
    name: name(called),
    name_key: called,
    class: "pc_barren",
    role: "planet",
    ...over,
  });

/** A system of `planets` planets about two stars, with an asteroid and a moon. */
function placed(id: number, planets: number): PlacedSystem {
  return {
    node: placedNode(id, -50, -20),
    details: systemDetails({
      planets: [
        body(100, "Primary", { class: "pc_g_star", role: "primary" }),
        body(101, "Companion", { class: "pc_g_star", role: "star" }),
        body(102, "Rock", { class: "pc_rock" }),
        body(103, "Moon", { role: "moon", moon: true }),
        ...Array.from({ length: planets }, (_, i) => body(110 + i, `World ${i + 1}`)),
      ],
    }),
    roll: null,
  };
}

/** The tags of row `key`. */
const tags = (html: string, key: string) => {
  const row = html.split(`id="as-row-${key}"`)[1].split('id="as-row-')[0];
  return [...row.matchAll(/class="as-tag[^"]*">([^<]+)</g)].map((found) => found[1]);
};

const SPAN = { planets: { min: 1, max: 6 } };

describe("what the window says of a system", () => {
  beforeEach(() => {
    useGameDataStore.setState({
      planetClasses: new Map(
        [
          planetClassView("pc_g_star"),
          planetClassView("pc_barren", false),
          planetClassView("pc_rock", false, null, { asteroid: true }),
        ].map((c) => [c.key, c]),
      ),
    });
  });

  it("names its planets, and no star, asteroid or moon with them", async () => {
    mockedIpc.getSpecialLayouts.mockResolvedValue([layout("pair", "Pair", {}, SPAN, true)]);
    mockedIpc.showNewSystems.mockResolvedValue([placed(6, 2)]);
    await openPicker({ x: -50, y: -20 });
    picker().highlight("pair");
    await until(() => expect(shown(render())).toContain("Planets World 1, World 2"));

    mockedIpc.showNewSystems.mockResolvedValue([placed(6, 0)]);
    picker().shuffle();
    await until(() => expect(shown(render())).toContain("Planets 0, from a possible 1 to 6"));
  });

  it("counts a cluster's planets over all its systems", async () => {
    const summary = { ...RATLINGS.summary, planets: { min: 5, max: 9 } };
    mockedIpc.getSpecialClusters.mockResolvedValue([{ ...RATLINGS, summary }]);
    mockedIpc.showNewSystems.mockResolvedValue([placed(6, 2), placed(7, 4), placed(8, 1)]);
    await openPicker({ x: -50, y: -20 });
    picker().highlight(RATLINGS_KEY);
    await until(() => expect(shown(render())).toContain("Planets 7, from a possible 5 to 9"));
    expect(shown(render())).toContain("3 systems · 5 to 9 planets");
  });

  it("gives how many a system the game rolls can have, and names those of one it can't change", async () => {
    await openWith(SCENARIO_RESULT);
    const ranged = layout("ranged", "Ranged", {}, SPAN, true);
    const still = layout("still", "Still", {}, { planets: { min: 2, max: 2 } });
    mockedIpc.getSpecialLayouts.mockResolvedValue([ranged, still]);
    mockedIpc.showNewSystems.mockResolvedValue([placed(6, 2)]);
    await openPicker({ x: -50, y: -20 });
    picker().highlight("ranged");
    await until(() => expect(picker().shown?.key).toBe("ranged"));
    expect(shown(render())).toContain("Planets 1 to 6 planets");
    picker().highlight("still");
    await until(() => expect(shown(render())).toContain("Planets World 1, World 2"));
  });

  it("doesn't repeat under Notable the planets it names", async () => {
    const named = ["World 1", "Relic"].map((held) => ({ key: held, name: held, every: true }));
    mockedIpc.getSpecialLayouts.mockResolvedValue([
      layout("pair", "Pair", {}, { planets: { min: 1, max: 1 }, named_bodies: named }),
    ]);
    mockedIpc.showNewSystems.mockResolvedValue([placed(6, 1)]);
    await openPicker({ x: -50, y: -20 });
    picker().highlight("pair");
    await until(() => expect(shown(render())).toContain("Planets World 1 Notable Relic"));
  });

  it("marks a system in the galaxy whose story another system there keeps, and names that one", async () => {
    await openPicker({ x: -50, y: -20 });
    picker().highlight(SOL.layout.key);
    const html = render();
    expect(tags(html, SOL.layout.key)).toEqual(["In this galaxy", "Unique"]);
    expect(html).toContain(
      '<div class="pick-note warn">Vega already has this event chain, so it stays there.</div>',
    );
  });

  it("offers Shuffle where the layout says a seed changes something, and not where it doesn't", async () => {
    const moons = layout("moons", "Moons", {}, METAL.summary, true);
    mockedIpc.getSpecialLayouts.mockResolvedValue([METAL, moons]);
    await openPicker({ x: -50, y: -20 });
    picker().highlight(METAL.layout.key);
    expect(render()).not.toContain(">Shuffle<");
    picker().highlight("moons");
    expect(render()).toContain(">Shuffle<");
  });

  it("offers Shuffle for any roll that is refused", async () => {
    mockedIpc.showNewSystems.mockRejectedValueOnce(
      new Error("There can't be moons round an asteroid."),
    );
    await openPicker({ x: -50, y: -20 });
    picker().highlight(METAL.layout.key);
    await until(() => expect(shown(render())).toContain("There can't be moons round an asteroid."));
    expect(drawnButton("Place").disabled).toBe(true);
    drawnButton("Shuffle").onClick();
    await until(() => expect(shown(render())).not.toContain("There can't be moons"));
    render();
    expect(drawnButton("Place").disabled).toBe(false);

    mockedIpc.rollSpecialCluster.mockResolvedValue(REFUSED);
    picker().highlight(RATLINGS_KEY);
    await until(() => expect(picker().roll).toEqual(REFUSED));
    expect(render()).toContain(">Shuffle<");
  });

  it("shows where the system goes and the options over what it holds, which alone scrolls", async () => {
    await openPicker({ x: -50, y: -20 });
    picker().highlight(SOL.layout.key);
    const html = render();
    const [, detail] = html.split('class="browse-detail as-detail"');
    const [still, scrolled] = detail.split('class="as-more"');
    for (const seen of ['class="as-picture"', "browse-detail-name", 'class="as-map"']) {
      expect(still).toContain(seen);
    }
    expect(still).toContain("Join to nearby systems");
    expect(still.indexOf("browse-detail-name")).toBeLessThan(still.indexOf('class="as-map"'));
    for (const below of ["browse-facts", "pick-note warn", "as-key"]) {
      expect(still).not.toContain(below);
      expect(scrolled).toContain(below);
    }
  });
});
