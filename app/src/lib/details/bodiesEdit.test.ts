import { describe, expect, it } from "vitest";
import type { Op } from "../../generated/Op";
import type { PlanetSummary } from "../../generated/PlanetSummary";
import { planetClassView, planetPage, planetSummary } from "../../test/builders";
import { name } from "../../store/fixture";
import { keptLineOp } from "./orbitLines";
import {
  planAddModifier,
  planClass,
  planKeptLine,
  planRing,
  planSize,
  ringSpread,
  selectedBody,
  skipLine,
  type BodyOp,
  type SelectedBody,
} from "./bodiesEdit";
import { described } from "../../test/builders";

const CLASSES = new Map(
  [
    planetClassView("pc_b_star"),
    planetClassView("pc_desert", false, null, { change: "any" }),
    planetClassView("pc_ark", false, null, { change: "never" }),
    planetClassView("pc_habitat", false, null, {
      change: { structure: { district_set: "habitat", model: "orbital_habitat" } },
      becomes: ["pc_cosmogenesis_world"],
    }),
    planetClassView("pc_frozen", false, null, { habitable: false }),
  ].map((c) => [c.key, c]),
);

function body(id: number, label: string, over: Partial<PlanetSummary>, modifiers: string[] = []) {
  const summary = planetSummary({ id, name: name(label), name_key: label, size: 16, ...over });
  const page = planetPage({
    id,
    class: summary.class,
    timed_modifiers: modifiers.map((modifier) => ({ modifier, days: -1 })),
  });
  const held = { deposits: [], modifiers: page.timed_modifiers.map((t) => t.modifier) };
  const rows = { deposits: { features: [], blockers: [], addWarnings: () => [] }, modifiers: [] };
  return selectedBody({ summary, rows, held }, label, {
    planetClasses: CLASSES,
    starClasses: new Map(),
    megastructures: new Set([4]),
  });
}

/** Stands in for the op each body's own page sends, which the store's adapter test pins. */
const touch: BodyOp = (b): Op => ({ type: "RenameBody", body: b.id, name: b.name });

const BODIES: SelectedBody[] = [
  body(1, "Meissa", { class: "pc_b_star" }),
  body(2, "Meissa I", { class: "pc_desert" }),
  body(3, "Meissa III", { class: "pc_frozen" }, ["terraforming_candidate"]),
  body(4, "Meissa IV", { class: "pc_frozen" }),
  body(5, "Meissa Ark", { class: "pc_ark" }),
];

describe("what an edit of several bodies skips, and the line it leaves", () => {
  it("names the bodies a modifier add passes over and why", () => {
    const plan = planAddModifier(
      BODIES,
      { modifier: "terraforming_candidate", feature: null, flags: [] },
      "Terraforming Candidate",
      "Meissa #1",
      touch,
    );
    expect(plan.note).toBe(
      "Added Terraforming Candidate to 3 planets. Skipped the star and Meissa III, which has it.",
    );
  });

  it("leaves a built world out of a class change, though its own page can change it", () => {
    const habitat = body(6, "Meissa Habitat", { class: "pc_habitat" });
    expect(skipLine([habitat], "class")?.title).toBe("Meissa Habitat keeps its class");
  });

  it("skips a star, a class that never changes and a planet with a megastructure for class", () => {
    expect(skipLine(BODIES, "class")).toEqual({
      text: "Skips the star, 1 planet with a megastructure and 1 planet that keeps its class.",
      title: "Meissa is a star\nMeissa IV has a megastructure\nMeissa Ark keeps its class",
    });
    const plan = planClass(BODIES, "pc_desert", "Desert", CLASSES, "Meissa #1", touch);
    expect(plan.op?.type === "Batch" && plan.op.ops.length).toBe(1);
    expect(plan.note).toBe(
      "Changed 1 planet to Desert. Skipped the star, 1 planet with a megastructure, 1 planet that keeps its class and Meissa I, which is already Desert.",
    );
  });

  it("says nothing changed when every body has the size already", () => {
    expect(planSize(BODIES, 16, "Meissa #1", touch)).toEqual({
      op: null,
      note: expect.any(String),
    });
    expect(planSize(BODIES, 0, "Meissa #1", touch)).toEqual({ op: null, note: null });
  });

  it("names a planet whose class the game data doesn't list, and counts only the planets changed", () => {
    const without = new Map([...CLASSES].filter(([key]) => key !== "pc_frozen"));
    const plan = planClass(BODIES, "pc_desert", "Desert", without, "Meissa #1", touch);
    expect(plan.op).toEqual(null);
    expect(plan.note).toBe(
      "Nothing changed. Skipped the star, 1 planet with a megastructure, 1 planet that keeps its class, Meissa I, which is already Desert and Meissa III, whose class the game data doesn't list.",
    );
  });
});

describe("the rings of several bodies", () => {
  const RINGS: SelectedBody[] = [
    body(1, "Meissa II", { class: "pc_frozen", ring: true }),
    body(2, "Meissa IIa", { class: "pc_frozen", moon: true, parent: 1, ring: true }),
    body(3, "Meissa IIb", { class: "pc_frozen", moon: true, parent: 1, ring: false }),
  ];

  it("takes a moon's ring away, and leaves out a moon without one", () => {
    expect(ringSpread(RINGS)).toEqual({ has: 2, of: 2 });
    expect(skipLine(RINGS, "ring")).toEqual({
      text: "Skips 1 moon.",
      title: "Meissa IIb is a moon without a ring",
    });
    expect(
      planRing(RINGS, false, "Meissa #1", (b) => ({ type: "SetBodyRing", body: b.id, ring: false }))
        .op,
    ).toEqual({
      type: "Batch",
      description: described("Removed the ring from 2 planets in Meissa #1"),
      ops: [
        { type: "SetBodyRing", body: 1, ring: false },
        { type: "SetBodyRing", body: 2, ring: false },
      ],
    });
  });

  it("keeps one line for two stars that share an orbit, and passes over a body that keeps one", () => {
    const stars = [
      body(795, "Resolve A", { orbit: 30, kept_line: null }),
      body(796, "Resolve B", { orbit: 30, kept_line: null }),
      body(798, "Resolve D", { orbit: 100, kept_line: 2 }),
    ];
    const plan = planKeptLine(stars, true, "Stewarts Resolve #45", (b) =>
      keptLineOp(45, b.summary, true),
    );
    expect(plan.op).toEqual({
      type: "Batch",
      description: described("Kept a line at the orbit of 2 planets in Stewarts Resolve #45"),
      ops: [{ type: "AddOrbitalLine", system: 45, orbit: 30, around: null }],
    });
  });
});
