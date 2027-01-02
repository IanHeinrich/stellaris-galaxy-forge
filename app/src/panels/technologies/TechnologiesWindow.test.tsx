import { renderToStaticMarkup } from "react-dom/server";
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../useTextureUrl", () => ({
  useTextureUrl: () => undefined,
  useTextureFailed: () => false,
}));
vi.mock("zustand", () => import("../../test/zustandSnapshot"));

import type { ResearchView } from "../../generated/ResearchView";
import { ready, WAITING } from "../../lib/read";
import {
  CATALOGUE,
  research,
  standing,
  technology,
} from "../../lib/technologies/technologyFixture";
import { countryNode, editResult, OPEN_RESULT } from "../../store/fixture";
import { useGameDataStore } from "../../store/gameDataStore";
import { holdPage } from "../../store/pages/pageFixture";
import { usePageStore } from "../../store/pages/pageStore";
import { useTechnologiesStore } from "../../store/pickers/technologiesStore";
import { armSession, resetStores } from "../../store/storeFixture";
import { drawnBy, drawnButton } from "../../test/drawn";
import { shown } from "../../test/elements";
import { mockedIpc } from "../../test/ipc";
import { openWith } from "../../test/session";
import { until } from "../../test/wait";
import { TechnologiesWindow } from "./TechnologiesWindow";
import { TechnologyTree } from "./tree/TechnologyTree";

const EMPIRE = countryNode();

/** The window opened on `technology`, over an empire whose research is `view`. */
function opened(technology: string, view: ResearchView = research()): string {
  holdPage("research", EMPIRE.id, view);
  useTechnologiesStore.getState().open(EMPIRE.id, technology);
  return shown(renderToStaticMarkup(<TechnologiesWindow />));
}

beforeEach(async () => {
  resetStores();
  armSession();
  usePageStore.getState().clear();
  await openWith(OPEN_RESULT, { galaxy: { countries: [EMPIRE] } });
  useGameDataStore.setState({ status: "ready", technologies: ready([...CATALOGUE]) });
});

describe("the technologies window", () => {
  it("says why a technology isn't on offer, and what it takes to research it", () => {
    const text = opened("tech_battleships");
    expect(text).toContain("Why it isn't an option");
    expect(text).toMatch(/Tier 2 Engineering technologies\s*2 of 6/);
    expect(text).toContain("Set as current research");
  });

  it("shows how each stands by a sign in the list, which says so when hovered", () => {
    holdPage("research", EMPIRE.id, research());
    useTechnologiesStore.getState().open(EMPIRE.id, "tech_hulls");
    const html = renderToStaticMarkup(<TechnologiesWindow />);
    expect(html).toContain('role="img" aria-label="Tier 3 is locked" title="Tier 3 is locked"');
    expect(html).toContain('title="Level 2"');
  });

  it("says how much a technology improves, and links a ship part to the wiki", () => {
    holdPage("research", EMPIRE.id, research());
    useTechnologiesStore.getState().open(EMPIRE.id, "tech_battleships");
    const html = renderToStaticMarkup(<TechnologiesWindow />);
    expect(html).toContain("<span>Naval Capacity</span><span>+20</span>");
    expect(html).toContain('title="Find Lances on the Stellaris wiki"');
    expect(html).toMatch(/class="tech-gift"><svg.*?<span>Battleship/);
    expect(html).not.toContain("Find Battleship on the Stellaris wiki");
  });

  it("shows an area as a tree, with what a technology needs from another area", () => {
    useTechnologiesStore.getState().showAs(true);
    holdPage("research", EMPIRE.id, research());
    useTechnologiesStore.getState().open(EMPIRE.id, "tech_battleships");
    const html = renderToStaticMarkup(<TechnologiesWindow />);
    expect(html).toContain('aria-label="Engineering technologies"');
    expect(html).toMatch(/class="tree-card [^"]*chosen[^"]*"[^>]*title="Battleships"/);
    expect(html).not.toContain('title="Artificial Dragonscales"');
    useTechnologiesStore.getState().showAs(false);
  });

  it("opens the tree with none chosen, and its filters can be hidden", () => {
    useTechnologiesStore.getState().showAs(true);
    holdPage("research", EMPIRE.id, research());
    useTechnologiesStore.getState().open(EMPIRE.id);
    const html = renderToStaticMarkup(<TechnologiesWindow />);
    expect(html).toContain('class="browse-cols no-detail"');
    expect(html).toContain("Hide filters");

    drawnButton("Hide filters").onClick();
    const without = renderToStaticMarkup(<TechnologiesWindow />);
    expect(without).toContain("no-filters");
    expect(without).toContain("Show filters");

    useTechnologiesStore.getState().showAs(false);
    expect(renderToStaticMarkup(<TechnologiesWindow />)).not.toContain("no-filters");
    useTechnologiesStore.getState().hideFilters(false);
  });

  it("fades what the filters leave out of the tree, with none chosen too", () => {
    const row = (key: string, at: number) => ({
      at,
      def: technology(key, { area: "physics" }),
      standing: null,
      level: 0,
    });
    const byKey = new Map(["tech_a", "tech_b"].map((key, i) => [key, row(key, i)]));
    const drawn = (lit: ReadonlySet<string> | null) =>
      renderToStaticMarkup(
        <TechnologyTree
          rows={[...byKey.values()]}
          byKey={byKey}
          tiers={[]}
          chosen={null}
          lit={lit}
          onChoose={() => undefined}
        />,
      );
    expect(drawn(new Set(["tech_a"])).match(/class="tree-card [^"]*dim/g)).toHaveLength(1);
    expect(drawn(null)).not.toMatch(/class="tree-card [^"]*(dim|faded)/);
  });

  it("closes the details beside the tree, which the list keeps", () => {
    useTechnologiesStore.getState().showAs(true);
    opened("tech_hulls");
    expect(renderToStaticMarkup(<TechnologiesWindow />)).toContain('aria-label="Close details"');
    useTechnologiesStore.getState().showAs(false);
    expect(renderToStaticMarkup(<TechnologiesWindow />)).not.toContain("Close details");
  });

  it("offers to remove what relies on a technology with it", () => {
    const text = opened("tech_hulls");
    expect(text).toContain("Remove with 1 built on it");
    expect(text).toContain("Remove only this one");
  });

  it("removes no technology that the game gives back", () => {
    expect(opened("tech_anti_gravity")).toContain("This empire starts with the technology");
  });

  it("says that one only comes from a special unlock, beside what it needs", () => {
    const text = opened("tech_gift");
    expect(text).toContain("This never becomes a research option by chance.");
    expect(text).not.toContain("Why it isn't an option");
  });

  it("gives the chance of a possible next option as an estimate, with what sways it", () => {
    const chance = {
      estimate: { kind: "about" as const, percent: 20 },
      reasons: [{ more: true, with: true, name: "Materialist" }],
    };
    const standings = CATALOGUE.map(() => standing({ chance }));
    const text = opened("tech_battleships", research({ standings }));
    expect(text).toMatch(/Estimated chance\s*About 20%\s*More likely with Materialist/);
    expect(opened("tech_gift")).not.toContain("Estimated chance");
  });

  it("names what can give a technology only while it is a special unlock", () => {
    const standings = CATALOGUE.map(() => standing({ status: "can_be_offered" }));
    expect(opened("tech_gift", research({ standings }))).not.toContain("Can be given by");
  });

  it("names what can give a special unlock, by how much of it that gives", () => {
    const text = opened("tech_gift");
    expect(text).toMatch(/Can be given by\s*Dragon Hunt\s*Ascension perk/);
    expect(text).toMatch(/Can gain progress from\s*Sky Dragon Vanquished\s*Event\s*3 more/);
    expect(text).not.toContain("Can become a research option through");
    expect(text).not.toContain("couldn't find what gives it");
  });

  it("says so when it doesn't know what gives a special unlock", () => {
    const standings = CATALOGUE.map(() => standing({ status: "from_events" }));
    const text = opened("tech_battleships", research({ standings }));
    expect(text).toContain("Forge couldn't find what gives it in the game's files.");
  });

  it("says what rules an empire out, and keeps it as no option that it does", () => {
    const standings = CATALOGUE.map(() =>
      standing({ status: "cant_be_offered", barred: [{ kind: "nomads_only" }] }),
    );
    const text = opened("tech_battleships", research({ standings }));
    expect(text).toContain("An empire that lives on arkships");
    expect(text).toContain("so it can't be added");
  });
});

describe("what the empire researches now", () => {
  it("has the progress of what it researches and the stored points of each area", () => {
    const html = (opened("tech_hulls"), renderToStaticMarkup(<TechnologiesWindow />));
    expect(html).toContain('aria-label="Physics: Progress"');
    expect(html).toContain('value="1235"');
    expect(html).toContain('title="1,234 points. The base cost is 1,000."');
    expect(html).not.toContain('aria-label="Society: Progress"');
    expect(html).toContain('aria-label="Society: Stored"');
  });

  it("finishes what it researches", async () => {
    mockedIpc.applyOp.mockResolvedValue(editResult());
    mockedIpc.getResearch.mockResolvedValue(research());
    drawnBy(() => opened("tech_hulls"));
    drawnButton("Finish").onClick();
    await until(() => expect(mockedIpc.applyOp).toHaveBeenCalledTimes(1));
  });

  it("can still be changed without game data", () => {
    useGameDataStore.setState({ status: "idle", technologies: WAITING });
    const html = (opened("tech_hulls"), renderToStaticMarkup(<TechnologiesWindow />));
    expect(html).toContain("Load the game data to see and change technologies.");
    expect(html).toContain('aria-label="Physics: Progress"');
  });
});
