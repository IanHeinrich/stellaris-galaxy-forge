import { describe, expect, it } from "vitest";
import type { Feature } from "../generated/Feature";
import type { LeftOut } from "../generated/LeftOut";
import type { PickSummary } from "../generated/PickSummary";
import type { SystemNode } from "../generated/SystemNode";
import { pickSummary, systemNode } from "../test/builders";
import { addedAmong, deleteAddedLabel, pickCard, specialMarks } from "./addSystem";
import { msg } from "./i18n";

describe("the Delete added systems entry", () => {
  const systems = new Map<number, SystemNode>(
    [0, 3, 6, 7, 8].map((id) => [id, systemNode({ id, x: id, added: id > 5 })]),
  );

  it("counts the added systems and the file's own it skips", () => {
    const label = (ids: number[]) => {
      const among = addedAmong(systems, ids);
      return deleteAddedLabel(among.length, ids.length - among.length);
    };
    expect(label([6, 8])).toBe("Delete 2 added systems");
    expect(label([0, 6, 3, 8, 7])).toBe("Delete 3 added systems (leaves 2 already in the save)");
    expect(label([7, 0])).toBe("Delete 1 added system (leaves 1 already in the save)");
    expect(label([0, 3])).toBeNull();
  });
});

describe("a special layout's card", () => {
  const line = (card: ReturnType<typeof pickCard>, label: string) =>
    card.lines.find((l) => l.label === label)?.text;

  it("names what it comes with, and says nothing when it comes with nothing", () => {
    const card = pickCard(
      pickSummary({
        comes_with: [
          { kind: "anomaly", key: "BREACHSEALER_CAT", name: "Breachsealer" },
          { kind: "dig_site", key: "site_graveyard", name: "Tiyanki Graveyard" },
        ],
      }),
      "Seddom",
    );
    expect(line(card, "Comes with")).toBe("Breachsealer, Tiyanki Graveyard");
    const bare = pickCard(pickSummary(), "Seddom");
    expect(bare.lines.map((l) => l.label)).toEqual(["Star", "Planets"]);
  });

  it("lists what it plants under Comes without when its extras are left out", () => {
    const card = pickCard(
      pickSummary({
        comes_with: [{ kind: "anomaly", key: "BREACHSEALER_CAT", name: "Breachsealer" }],
        comes_without: ["ambient_objects"],
      }),
      "Seddom",
      { kind: "built", extras: false },
    );
    expect(line(card, "Comes with")).toBeUndefined();
    expect(line(card, "Comes without")).toBe("Breachsealer, debris, wrecks and storms");
  });

  it("lists neither, and no missing DLC, where the game runs the layout's script", () => {
    const card = pickCard(
      pickSummary({
        comes_with: [{ kind: "anomaly", key: "BREACHSEALER_CAT", name: "Breachsealer" }],
        comes_without: ["ambient_objects"],
        dlc: { name: "Cosmic Storms", met: false },
      }),
      "Seddom",
      { kind: "script" },
    );
    expect(line(card, "Comes with")).toBeUndefined();
    expect(line(card, "Comes without")).toBeUndefined();
    expect(line(card, "DLC")).toBe("Cosmic Storms");
    expect(card.missingDlc).toBeNull();
  });

  it("names every kind it comes without in plain words, in the order given", () => {
    const every: LeftOut[] = [
      "pre_ftl_civilisation",
      "colony",
      "empire",
      "fleets",
      "starbase",
      "anomaly",
      "dig_site",
      "spawned_planets",
      "ambient_objects",
    ];
    expect(line(pickCard(pickSummary({ comes_without: every }), "Seddom"), "Comes without")).toBe(
      "a pre-FTL civilisation, colonies and pops, its empire, fleets and guardians, a starbase, an anomaly, a dig site, some of its planets, debris, wrecks and storms",
    );
    expect(
      line(pickCard(pickSummary({ comes_without: ["fleets"] }), "Seddom"), "Comes without"),
    ).toBe("fleets and guardians");
  });

  it("says in a sentence of its own that a cluster's home leaves its cluster's other systems out", () => {
    const card = pickCard(pickSummary({ comes_without: ["cluster_systems", "fleets"] }), "Home");
    expect(line(card, "Comes without")).toBe("fleets and guardians");
    expect(card.clusterSystems).toBe("Its event chain also uses the other systems of its cluster.");
    expect(pickCard(pickSummary(), "Home").clusterSystems).toBeNull();
  });

  it("names the system that keeps the event chain as the map does, whatever the layout is called", () => {
    const kept = { story_kept: { system: 5 }, max_instances: 1, in_galaxy: 0 };
    const card = pickCard(pickSummary(kept), "Sol", undefined, { storyAt: "Helios" });
    expect(card.storyKept).toBe("Helios already has this event chain, so it stays there.");
    expect(card.unique).toBeNull();
    const unplaced = pickCard(pickSummary({ story_kept: { system: null } }), "Tiyun Ort");
    expect(unplaced.storyKept).toBe(
      "This galaxy already has this event chain, so it stays where it is.",
    );
    expect(pickCard(pickSummary(), "Tiyun Ort").storyKept).toBeNull();
  });

  it("marks a layout in the galaxy exactly when its card says it is there", () => {
    const pick = { in_galaxy: 0, dlc: null };
    const marked = (over: Partial<PickSummary>) => {
      const summary = pickSummary(over);
      const card = pickCard(summary, "Sol", undefined, { layout: true });
      const said = card.unique?.warn === true || card.storyKept !== null;
      const { inGalaxy } = specialMarks({ ...pick, in_galaxy: over.in_galaxy ?? 0 }, summary);
      expect(inGalaxy).toBe(said);
      return inGalaxy;
    };
    expect(marked({})).toBe(false);
    expect(marked({ in_galaxy: 1 })).toBe(true);
    expect(marked({ max_instances: 2, in_galaxy: 1 })).toBe(false);
    expect(marked({ max_instances: 1, in_galaxy: 1 })).toBe(true);
    expect(marked({ in_galaxy: 0, story_kept: { system: 5 } })).toBe(true);
    expect(marked({ max_instances: 1, in_galaxy: 0, story_kept: { system: 5 } })).toBe(true);
  });

  it("says a layout with no limit is in the galaxy, unless its event chain says so", () => {
    const said = (over: Partial<PickSummary>) =>
      pickCard(pickSummary(over), "Sol", undefined, { layout: true }).unique;
    expect(said({ in_galaxy: 1 })).toEqual({
      text: "Already in this galaxy (1). You can still place it.",
      warn: true,
    });
    expect(said({ in_galaxy: 0 })).toBeNull();
    expect(said({ in_galaxy: 1, story_kept: { system: 5 } })).toBeNull();
    // The system being changed is no other one that has it.
    const others = (over: Partial<PickSummary>, own: number) =>
      pickCard(pickSummary(over), "Sol", undefined, { layout: true, own }).unique?.text ?? null;
    expect(others({ in_galaxy: 1 }, 1)).toBeNull();
    expect(others({ in_galaxy: 3 }, 1)).toBe("Already in this galaxy (2). You can still place it.");
    expect(others({ in_galaxy: 1, max_instances: 1 }, 1)).toBeNull();
    // A star's count is of every system with that star.
    expect(pickCard(pickSummary({ in_galaxy: 117 }), "Class G Star").unique).toBeNull();
  });

  const feature = (name: string, every = true): Feature => ({ key: name, name, every });

  it("leaves out of Notable what the planets already name, and what it said once", () => {
    const summary = pickSummary({
      named_bodies: [feature("Earth"), feature("Luna"), feature("Mars"), feature("Vault", false)],
      notable_classes: [feature("Luna"), feature("Broken World")],
    });
    const card = pickCard(summary, "Sol", undefined, { planets: ["Earth", "Mars"] });
    expect(line(card, "Notable")).toBe("Luna, Vault (sometimes), Broken World");
    const every = pickSummary({ named_bodies: [feature("Earth")] });
    expect(line(pickCard(every, "Sol", undefined, { planets: ["Earth"] }), "Notable")).toBe(
      undefined,
    );
  });

  it("keeps what a cluster's systems hold to a few names", () => {
    const names = ["Ratling Prime", "Tar", "Husk", "Shard", "Vault", "Broken World"];
    const cluster = { storyKept: msg("core.cluster.junk_ratlings.story_kept") };
    const notable = (count: number) =>
      line(
        pickCard(
          pickSummary({ named_bodies: names.slice(0, count).map((n) => feature(n)) }),
          cluster,
        ),
        "Notable",
      );
    expect(notable(4)).toBe("Ratling Prime, Tar, Husk, Shard");
    expect(notable(6)).toBe("Ratling Prime, Tar, Husk and 3 more");
  });

  it("speaks of a cluster's systems together", () => {
    const stars = [
      { key: "sc_pulsar", name: "Pulsar" },
      { key: "sc_m", name: "Class M Star" },
      { key: "sc_k", name: "Class K Star" },
      { key: "sc_g", name: "Class G Star" },
    ];
    const card = pickCard(pickSummary({ star_classes: stars, story_kept: { system: null } }), {
      storyKept: msg("core.cluster.junk_ratlings.story_kept"),
    });
    expect(line(card, "Stars")).toBe("Pulsar, Class M Star, Class K Star and Class G Star");
    expect(card.storyKept).toBe(
      "The Junk Ratlings are already in this galaxy, so their event chain stays with those.",
    );
  });
});
