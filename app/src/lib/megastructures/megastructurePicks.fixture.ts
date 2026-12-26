/**
 * The megastructure types of an install with Gigastructural Engineering over it, their names, and
 * what the shell offers at each spot: what the Add megastructure dialog's tests list from.
 */
import type { MegastructureFit } from "../../generated/MegastructureFit";
import type { MegastructureVariant } from "../../generated/MegastructureVariant";
import type { MegastructureView } from "../../generated/MegastructureView";
import {
  megastructureEntries,
  type MegastructureEntry,
  type MegastructureSpot,
} from "./megastructurePicks";
import { msg } from "../i18n";
import {
  inRows,
  megastructureFits,
  megastructureSwap,
  megastructureTypeView,
} from "../../test/builders";

export const onStar = { place: "body", star_only: true } as const;
const onAny = { place: "body", star_only: false } as const;
const outside = { place: "free", outside_gravity_well: true } as const;
const inside = { place: "free", outside_gravity_well: false } as const;
export const ringWorld = { place: "unsupported", why: { kind: "ring_world" } } as const;
export const GIGA = "Gigastructural Engineering";
export const giga = { source: GIGA, base_game: false } as const;

export const ruin = (
  key: string,
  variant: MegastructureVariant,
  of: string,
  over: Partial<MegastructureView> = {},
) => megastructureTypeView(key, { variant, variant_of: of, ...over });
const hidden = (why: "not_built" | "ship_entity" | "leaves_fleet" | "not_offered_yet") =>
  ({ offer: "hidden", why }) as const;

/** Types each built over the one before, the first over `first`. */
function chain(
  keys: readonly string[],
  over: Partial<MegastructureView> = {},
  first: string[] = [],
): MegastructureView[] {
  return keys.map((key, i) =>
    megastructureTypeView(key, { upgrade_from: i === 0 ? first : [keys[i - 1]], ...over }),
  );
}

/**
 * The install's types with Giga over them, in file order, shaped as the registry reads them:
 * Giga's star-class Dyson Spheres are built over the base game's site, its Star Lifter turns
 * into one per star class, and a Dyson Sphere stage is built over a finished Dyson Swarm.
 */
export const TYPES: ReadonlyMap<string, MegastructureView> = inRows(
  new Map(
    [
      megastructureTypeView("think_tank_1", { upgrade_from: ["think_tank_0"], placement: onAny }),
      megastructureTypeView("think_tank_0", { placement: onAny }),
      megastructureTypeView("think_tank_3", { upgrade_from: ["think_tank_1"], placement: onAny }),
      megastructureTypeView("think_tank_4", {
        upgrade_from: ["think_tank_3"],
        placement: onAny,
        script_only: true,
        offer: hidden("not_built"),
      }),
      ...chain(
        [
          "mega_art_installation_0",
          "mega_art_installation_1",
          "mega_art_installation_2",
          "mega_art_installation_3",
        ],
        { placement: onAny },
      ),
      ruin("think_tank_ruined", "ruined", "think_tank_1", { placement: onAny }),
      ruin("think_tank_permanently_ruined", "permanently_ruined", "think_tank_1", {
        placement: onAny,
      }),
      ruin("think_tank_restored", "restored", "think_tank_1", {
        upgrade_from: ["think_tank_ruined"],
        placement: onAny,
      }),
      ...chain(["dyson_sphere_0", "dyson_sphere_5"], { placement: onStar, source: GIGA }),
      ruin("dyson_sphere_ruined", "ruined", "dyson_sphere_0", { placement: onStar, source: GIGA }),
      ruin("dyson_sphere_restored", "restored", "dyson_sphere_0", {
        upgrade_from: ["dyson_sphere_ruined"],
        placement: onStar,
        source: GIGA,
      }),
      ...chain(
        ["dyson_sphere_0_a_star", "dyson_sphere_1_a_star", "dyson_sphere_2_a_star"],
        { placement: onStar, ...giga },
        ["dyson_sphere_0"],
      ).map((type) =>
        type.key === "dyson_sphere_2_a_star"
          ? { ...type, upgrade_from: [...type.upgrade_from, "dyson_swarm_3"] }
          : type,
      ),
      megastructureTypeView("dyson_sphere_5_a_star", {
        upgrade_from: ["dyson_sphere_2_a_star"],
        placement: onStar,
        ...giga,
      }),
      ...chain(["dyson_sphere_0_o_star", "dyson_sphere_5_o_star"], { placement: onStar, ...giga }, [
        "dyson_sphere_0",
      ]),
      ruin("dyson_sphere_ruined_a_star", "ruined", "dyson_sphere_0", {
        placement: onStar,
        ...giga,
      }),
      ruin("dyson_sphere_restored_a_star", "restored", "dyson_sphere_0", {
        upgrade_from: ["dyson_sphere_ruined_a_star"],
        placement: onStar,
        ...giga,
      }),
      ...chain(["dyson_swarm_1", "dyson_swarm_3"], { placement: onStar, ...giga }),
      megastructureTypeView("star_lifter_0", {
        placement: onStar,
        turns_into: ["star_lifter_0_o_star"],
        swaps: [megastructureSwap("star_lifter_0_o_star", { classes: ["pc_o_star"] })],
        ...giga,
      }),
      megastructureTypeView("star_lifter_5", {
        upgrade_from: ["star_lifter_0"],
        placement: onStar,
        ...giga,
      }),
      ...chain(["star_lifter_0_o_star", "star_lifter_5_o_star"], { placement: onStar, ...giga }),
      megastructureTypeView("automated_stripmine_1", {
        planet_change: { class: "pc_strip_mined", size: null },
        ...giga,
      }),

      megastructureTypeView("alderson_disk_1", {
        placement: { place: "unsupported", why: { kind: "whole_structure", star_only: true } },
        ...giga,
      }),
      megastructureTypeView("uf_hyperlane_a", { placement: onStar, ...giga }),
      megastructureTypeView("gateway_0", { placement: outside, source: GIGA }),
      megastructureTypeView("gateway_final", {
        upgrade_from: ["gateway_0"],
        placement: outside,
        bypass_type: "gateway",
        source: GIGA,
      }),
      ruin("gateway_derelict", "derelict", "gateway_0", {
        placement: outside,
        bypass_type: "gateway",
        offer: hidden("not_built"),
      }),
      megastructureTypeView("blokkat_dummy_mega", {
        upgrade_from: ["gateway_final"],
        placement: outside,
        script_only: true,
        source: GIGA,
      }),
      megastructureTypeView("hyper_relay", { placement: outside, bypass_type: "relay_bypass" }),
      megastructureTypeView("shroud_seal", { placement: inside, offer: hidden("not_offered_yet") }),
      megastructureTypeView("colossus_dummy", {
        placement: onStar,
        script_only: true,
        offer: hidden("ship_entity"),
      }),
      megastructureTypeView("giga_battleship_ruined", { placement: inside, ...giga }),
      megastructureTypeView("giga_battleship_restored", {
        upgrade_from: ["giga_battleship_ruined"],
        placement: inside,
        offer: hidden("leaves_fleet"),
        ...giga,
      }),
      megastructureTypeView("mod_beacon", {
        placement: onStar,
        source: "Zeta Structures",
        base_game: false,
      }),
      megastructureTypeView("lgate_base", { bypass_type: "lgate", placement: outside }),
      megastructureTypeView("ring_world_1", { placement: onStar }),
      megastructureTypeView("ring_world_2_intermediate", {
        upgrade_from: ["ring_world_1"],
        placement: ringWorld,
      }),
      megastructureTypeView("ring_world_2", {
        upgrade_from: ["ring_world_2_intermediate"],
        placement: ringWorld,
        script_only: true,
      }),
      megastructureTypeView("ring_world_ruined", { placement: ringWorld, script_only: true }),
      megastructureTypeView("ring_world_restored", {
        upgrade_from: ["ring_world_ruined"],
        placement: ringWorld,
      }),
    ].map((t) => [t.key, t]),
  ),
  [
    [
      ["build", "think_tank_0", "think_tank_1", "think_tank_3", "think_tank_4"],
      ["ruins", "think_tank_ruined", "think_tank_restored"],
      ["ruins", "think_tank_permanently_ruined"],
    ],
    [
      [
        "build",
        "mega_art_installation_0",
        "mega_art_installation_1",
        "mega_art_installation_2",
        "mega_art_installation_3",
      ],
    ],
    [
      ["build", "dyson_sphere_0", "dyson_sphere_5"],
      [
        "variant",
        "dyson_sphere_0_a_star",
        "dyson_sphere_1_a_star",
        "dyson_sphere_2_a_star",
        "dyson_sphere_5_a_star",
      ],
      ["variant", "dyson_sphere_0_o_star", "dyson_sphere_5_o_star"],
      ["ruins", "dyson_sphere_ruined", "dyson_sphere_restored"],
      ["ruins", "dyson_sphere_ruined_a_star", "dyson_sphere_restored_a_star"],
    ],
    [["build", "dyson_swarm_1", "dyson_swarm_3"]],
    [["build", "star_lifter_0", "star_lifter_5"]],
    [
      ["build", "gateway_0", "gateway_final"],
      ["variant", "blokkat_dummy_mega"],
      ["ruins", "gateway_derelict"],
    ],
    [["build", "giga_battleship_ruined", "giga_battleship_restored"]],
    [
      ["build", "ring_world_1", "ring_world_2_intermediate", "ring_world_2"],
      ["ruins", "ring_world_ruined", "ring_world_restored"],
    ],
  ],
  ["star_lifter_0_o_star", "star_lifter_5_o_star"],
);

export const NAMES = new Map([
  ["lgate_base", "L-Gate"],
  ["think_tank_0", "Science Nexus Site"],
  ["think_tank_1", "Science Nexus Hub"],
  ["think_tank_3", "Science Nexus"],
  ["think_tank_4", "The Groik Nexus"],
  ["think_tank_ruined", "Ruined Science Nexus"],
  ["think_tank_permanently_ruined", "Ruined Science Nexus"],
  ["think_tank_restored", "Science Nexus"],
  ["dyson_sphere_0", "​Dyson Sphere Site"],
  ["dyson_sphere_5", "Dyson Sphere"],
  ["dyson_sphere_ruined", "Ruined Dyson Sphere"],
  ["dyson_sphere_restored", "Dyson Sphere"],
  ["dyson_sphere_0_a_star", "​Dyson Sphere Site"],
  ["dyson_sphere_1_a_star", "Dyson Sphere Frame"],
  ["dyson_sphere_2_a_star", "Dyson Sphere: Initial"],
  ["dyson_sphere_5_a_star", "Dyson Sphere"],
  ["dyson_sphere_0_o_star", "O-Class Dyson Sphere Site"],
  ["dyson_sphere_5_o_star", "O-Class Dyson Sphere"],
  ["dyson_sphere_ruined_a_star", "Ruined Dyson Sphere"],
  ["dyson_sphere_restored_a_star", "Dyson Sphere"],
  ["dyson_swarm_1", "Dyson Swarm: Array"],
  ["dyson_swarm_3", "Dyson Swarm"],
  ["star_lifter_0", "Star Lifter Site"],
  ["star_lifter_5", "Star Lifter"],
  ["star_lifter_0_o_star", "O-Class Star Lifter Site"],
  ["star_lifter_5_o_star", "O-Class Star Lifter"],
  ["automated_stripmine_1", "Automated Strip Mine"],
  ["ring_world_1", "Ring World Site"],
  ["ring_world_2_intermediate", "Ring World Frame"],
  ["ring_world_2", "Ring World Frame Section"],
  ["ring_world_ruined", "Ruined Ring Section"],
  ["alderson_disk_1", "Alderson Disk Frame"],
  ["gateway_0", "Gateway Site"],
  ["gateway_final", "Gateway"],
  ["gateway_derelict", "Derelict Gateway"],
  ["hyper_relay", "Hyper Relay"],
  ["shroud_seal", "Shroud Seal"],
  ["mod_beacon", "Dyson Sphere"],
  ["mega_art_installation_0", "Mega Art Installation Site"],
  ["mega_art_installation_1", "Mega Art Installation: Nascency"],
  ["mega_art_installation_2", "Mega Art Installation: Maturity"],
  ["mega_art_installation_3", "Mega Art Installation"],
  ["colossus_dummy", "Colossus"],
  ["giga_battleship_ruined", "Wrecked Battleship"],
  ["giga_battleship_restored", "Battleship"],
]);

/**
 * The types the shell offers in space in this fixture. It offers the rest on a body, but the Strip
 * Mine, which changes its planet, not on a star. It refuses the Alderson Disk, because building it
 * also creates other planets or sections.
 */
export const IN_SPACE = new Set([
  "gateway_0",
  "gateway_final",
  "gateway_derelict",
  "blokkat_dummy_mega",
  "hyper_relay",
  "lgate_base",
  "shroud_seal",
  "giga_battleship_ruined",
  "giga_battleship_restored",
]);

const WHOLE = msg("errors.megastructure.whole_structure");

/** What the shell offers at `spot`, each type as itself, refused as it is unless `over` says. */
export function fitsAt(
  spot: MegastructureSpot,
  over: Readonly<Record<string, Partial<MegastructureFit>>> = {},
  types: ReadonlyMap<string, MegastructureView> = TYPES,
) {
  const offered = [...types.keys()].filter((key) =>
    spot.kind === "space"
      ? IN_SPACE.has(key)
      : !IN_SPACE.has(key) && !(spot.star && key === "automated_stripmine_1"),
  );
  return megastructureFits(offered, { alderson_disk_1: { refusal: WHOLE }, ...over });
}

export const entries = (
  spot: MegastructureSpot,
  over: Readonly<Record<string, Partial<MegastructureFit>>> = {},
) => megastructureEntries(TYPES, NAMES, fitsAt(spot, over));
export const planet: MegastructureSpot = { kind: "body", body: 12, star: false };
export const star: MegastructureSpot = { kind: "body", body: 1, star: true };
export const space: MegastructureSpot = { kind: "space", x: 30, y: 40 };

export const shape = (entry: MegastructureEntry | undefined) =>
  entry && {
    label: entry.label,
    section: entry.section,
    rows: entry.chains.map((chain) => [chain.kind, chain.label, chain.stages.map((s) => s.key)]),
  };

export const titles = (entry: MegastructureEntry | undefined) =>
  entry?.chains.map((chain) => chain.stages.map((s) => `${s.label} | ${s.short}`));

export const named = (
  list: readonly MegastructureEntry[],
  label: string,
  section: string | null = null,
) => list.find((entry) => entry.label === label && entry.section === section);
