import { describe, expect, it } from "vitest";
import type { MegastructureFit } from "../../generated/MegastructureFit";
import type { MegastructureView } from "../../generated/MegastructureView";
import { msg, t } from "../i18n";
import { inRows, megastructureTypeView } from "../../test/builders";
import {
  onStar,
  ringWorld,
  giga,
  ruin,
  TYPES,
  NAMES,
  fitsAt,
  star,
  shape,
  titles,
} from "./megastructurePicks.fixture";
import { RING_STAGE, RING_WORLD_LABEL, addLabel, entryHeading } from "./megastructureCopy";
import { megastructureEntries } from "./megastructurePicks";
import { ringWorldSizes } from "./ringWorldPicks";

describe("the Add megastructure dialog with Gigastructural Engineering's larger rings", () => {
  /** A Giga ring world size as the registry reads it: a site on the star, then its ring. */
  const gigaRing = (size: string, letter: string, radius: number): MegastructureView[] => {
    const ring = {
      ...giga,
      placement: ringWorld,
      ring_world_radius: radius,
      ring_world_refused_stages: ["damaged"],
    } satisfies Partial<MegastructureView>;
    return [
      megastructureTypeView(`ringworld_${size}_0`, {
        ...giga,
        placement: onStar,
        category: "Gigastructure",
      }),
      megastructureTypeView(`ringworld_${size}_1`, {
        ...ring,
        upgrade_from: [`ringworld_${size}_0`],
        portrait: `GFX_${size}`,
      }),
      megastructureTypeView(`ringworld_${letter}_3x_segment`, { ...ring, script_only: true }),
      megastructureTypeView(`ringworld_${size}_2`, {
        ...ring,
        upgrade_from: [`ringworld_${letter}_3x_segment`],
      }),
      ruin(`ring_world_${size}_ruined`, "ruined", `ringworld_${size}_0`, {
        ...ring,
        script_only: true,
      }),
    ];
  };
  const vanilla = (key: string, over: Partial<MegastructureView>) => ({
    ...TYPES.get(key)!,
    ...over,
  });
  const ring45 = { ring_world_radius: 45 };
  const RINGS: ReadonlyMap<string, MegastructureView> = inRows(
    new Map(
      [
        ...TYPES.values(),
        vanilla("ring_world_1", { category: "Megastructure" }),
        vanilla("ring_world_2_intermediate", { ...ring45, portrait: "GFX_ring_world" }),
        vanilla("ring_world_2", ring45),
        vanilla("ring_world_ruined", ring45),
        vanilla("ring_world_restored", ring45),
        ...gigaRing("titanic", "t", 90),
        ...gigaRing("behemoth", "b", 134),
      ].map((t) => [t.key, t]),
    ),
    [
      [
        ["build", "ringworld_titanic_0", "ringworld_titanic_1"],
        ["ruins", "ring_world_titanic_ruined"],
      ],
      [["build", "ringworld_t_3x_segment", "ringworld_titanic_2"]],
      [
        ["build", "ringworld_behemoth_0", "ringworld_behemoth_1"],
        ["ruins", "ring_world_behemoth_ruined"],
      ],
      [["build", "ringworld_b_3x_segment", "ringworld_behemoth_2"]],
    ],
  );
  const RING_NAMES = new Map([
    ...NAMES,
    ["ringworld_titanic_0", "Titanic Ringworld Site"],
    ["ringworld_titanic_1", "Titanic Ringworld Frame"],
    ["ringworld_behemoth_0", "Behemoth Ringworld Site"],
    ["ringworld_behemoth_1", "Behemoth Ringworld Frame"],
  ]);
  const ringEntries = (
    over: Readonly<Record<string, Partial<MegastructureFit>>> = {},
    ringSize: string | null = null,
  ) =>
    megastructureEntries(RINGS, RING_NAMES, fitsAt(star, over, RINGS), ringSize).filter(
      (entry) => entry.label === t(RING_WORLD_LABEL),
    );

  it("lists every ring world chain as one Ring World in the base game's section, with the vanilla ring's picture, and a size for each", () => {
    const [ring, ...others] = ringEntries();
    expect(others).toEqual([]);
    expect(entryHeading(ring)).toBe("Base game");
    expect(shape(ring)?.rows).toEqual([
      ["ring", null, ["ring_world_1", "ring_world_2_intermediate"]],
    ]);
    expect([ring.portrait, ring.category]).toEqual(["GFX_ring_world", "Megastructure"]);
    expect(ring.sizes.map((s) => [s.label, s.ring, s.stages, s.refused])).toEqual([
      ["Ring World", "ring_world_2_intermediate", ["finished", "frame", "ruined", "damaged"], null],
      ["Titanic", "ringworld_titanic_1", ["finished", "frame", "ruined"], null],
      ["Behemoth", "ringworld_behemoth_1", ["finished", "frame", "ruined"], null],
    ]);
    expect(ring.size).toBe(ring.sizes[0]);
    expect(titles(ring)).toEqual([["Ring World Site | Site", "Ring World | Ring"]]);
    expect(ringWorldSizes(RINGS, RING_NAMES).map((s) => [s.radius, s.name, s.label])).toEqual([
      [45, "Ring World", "Ring World"],
      [90, "Titanic Ringworld", "Titanic"],
      [134, "Behemoth Ringworld", "Behemoth"],
    ]);
  });

  it("labels each size by the words its name adds to the base game ring's, in any language", () => {
    const russian = new Map([
      ...NAMES,
      ["ring_world_1", "Кольцо Мир Участок"],
      ["ringworld_titanic_0", "Титанический Кольцомир Участок"],
      ["ringworld_behemoth_0", "Бегемотов Кольцомир Участок"],
    ]);
    expect(ringWorldSizes(RINGS, russian).map((s) => [s.radius, s.name, s.label])).toEqual([
      [45, "Кольцо Мир", t(RING_WORLD_LABEL)],
      [90, "Титанический Кольцомир", "Титанический"],
      [134, "Бегемотов Кольцомир", "Бегемотов"],
    ]);
  });

  it("adds the picked size's site and ring from the Site and Ring tiles, which keep the first size's keys", () => {
    const [ring] = ringEntries({}, "ringworld_titanic_1");
    const row = ring.chains[0];
    expect(row.stages.map((s) => [s.key, s.variant, s.label, s.short])).toEqual([
      ["ring_world_1", "ringworld_titanic_0", "Titanic Ringworld Site", "Site"],
      ["ring_world_2_intermediate", "ringworld_titanic_1", "Titanic Ringworld", t(RING_STAGE)],
    ]);
    expect(ring.size?.label).toBe("Titanic");
    expect(addLabel(row.stages[1], row)).toBe("Add Titanic Ringworld");
    expect(ring.portrait).toBe("GFX_ring_world");
  });

  it("greys out the size whose ring world type the shell refuses, on its size and its Ring tile", () => {
    const refused = "This ring would overlap the ring world at orbit 90.";
    const overlap = { refusal: msg("errors.megastructure.ring_overlap", { orbit: "90" }) };
    const over = { ringworld_titanic_1: overlap };
    expect(ringEntries(over)[0].sizes.map((s) => s.refused)).toEqual([null, refused, null]);
    const [titanic] = ringEntries(over, "ringworld_titanic_1");
    expect(titanic.chains[0].stages[1].refused).toBe(refused);
  });
});
