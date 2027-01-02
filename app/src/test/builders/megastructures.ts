import type { AmbientObjectView } from "../../generated/AmbientObjectView";
import type { RowOrigin } from "../../generated/RowOrigin";
import type { StructureSpawn } from "../../generated/StructureSpawn";
import type { MegastructureFit } from "../../generated/MegastructureFit";
import type { MegastructureRowKind } from "../../generated/MegastructureRowKind";
import type { MegastructureSummary } from "../../generated/MegastructureSummary";
import type { MegastructureSwap } from "../../generated/MegastructureSwap";
import type { MegastructureView } from "../../generated/MegastructureView";

/** An ambient object view of `key`, named from it, drawn by a model, and placed by no initializer. */
export function ambientObjectView(
  key: string,
  over: Partial<AmbientObjectView> = {},
): AmbientObjectView {
  return {
    key,
    name: key,
    entity: `${key}_entity`,
    selectable: true,
    show_name: true,
    description: null,
    portrait: `model:none:${key}_entity`,
    placed_by: [],
    ...over,
  };
}

/** The one `MegastructureSummary` builder: an ownerless row of `kind` at the centre. */
export function megastructureSummary(
  over: Partial<MegastructureSummary> & { kind: string },
): MegastructureSummary {
  return { id: 1, owner: null, planet: null, at: [0, 0], culture: null, ...over };
}

/**
 * Where a scenario row comes from: its initializer for a null `id`, else its system's own block
 * under `id`, edited where it stands unless `editable` is false.
 */
export function rowOrigin(id: number | null, editable = true): RowOrigin {
  return id === null ? { from: "initializer" } : { from: "effect", id, editable };
}

/** What a scenario says of a megastructure row from `origin`: it stands at the centre, surely. */
export function structureSpawn(
  origin: RowOrigin,
  over: Partial<StructureSpawn> = {},
): StructureSpawn {
  return { always: true, place: { kind: "centre" }, origin, ...over };
}

/**
 * The one `MegastructureView` builder: a type that draws `entity` where its row stands, added
 * on any body. Unless `over` says, it floats free as the game draws its model and offset.
 */
export function megastructureTypeView(
  key: string,
  over: Partial<MegastructureView> = {},
): MegastructureView {
  const view: Omit<MegastructureView, "floats_free" | "floats_free_on_star"> = {
    key,
    entity: `${key}_entity`,
    construction_entity: null,
    entity_offset: [0, 0],
    place_entity_on_planet_plane: false,
    scales_with_planet: false,
    construction_scale: 1,
    build_type: "around_planet",
    bypass_type: null,
    upgrade_from: [],
    rotate_to_center: true,
    produces: [],
    country_modifier: [],
    country_effects: [],
    construction_summary: [],
    habitat: false,
    habitat_orbital: false,
    host_planet: false,
    removes_host_moons: false,
    ring_world_refused: null,
    ring_world_radius: null,
    ring_world_refused_stages: [],
    portrait: null,
    category: null,
    ruined_orbital_ring: false,
    spawns_starbase: false,
    activates_gateway: false,
    sets_has_megastructure: false,
    may_stand_on_star: false,
    planet_possible_star: false,
    planet_only: false,
    script_only: false,
    turns_into: [],
    swaps: [],
    offer: { offer: "offered" },
    placement: { place: "body", star_only: false },
    planet_change: null,
    dismantle: { modifiers: [], deposits: [], variables: [] },
    source: null,
    base_game: true,
    variant_of: null,
    variant: null,
    progress: { progress: "finished" },
    row: { family: key, row: 0, kind: "build", stage: 0 },
    ring_world: false,
    ...over,
  };
  const [dx, dy] = view.entity_offset;
  return {
    ...view,
    floats_free: over.floats_free ?? !view.scales_with_planet,
    floats_free_on_star:
      over.floats_free_on_star ?? (!view.scales_with_planet && (dx !== 0 || dy !== 0)),
  };
}

/**
 * `types` with the types of each family placed in its rows, as the game data places them. Those
 * keyed in `unplaced` have no row, and any other stays a megastructure of its own.
 */
export function inRows(
  types: ReadonlyMap<string, MegastructureView>,
  families: readonly (readonly (readonly [MegastructureRowKind, ...string[]])[])[],
  unplaced: readonly string[] = [],
): Map<string, MegastructureView> {
  const placed = new Map(types);
  for (const rows of families) {
    const [, family] = rows[0];
    rows.forEach(([kind, ...keys], row) =>
      keys.forEach((key, stage) =>
        placed.set(key, { ...types.get(key)!, row: { family, row, kind, stage } }),
      ),
    );
  }
  for (const key of unplaced) placed.set(key, { ...types.get(key)!, row: null });
  return placed;
}

/** The one `MegastructureSwap` builder: a swap into `into` that asks nothing. */
export function megastructureSwap(
  into: string,
  over: Partial<MegastructureSwap> = {},
): MegastructureSwap {
  return {
    into,
    flags: [],
    no_flags: [],
    classes: null,
    not_classes: [],
    resolved: true,
    ...over,
  };
}

/**
 * The shell's fits for a spot: each of `kinds` offered as itself at the point (0, 0), with no
 * refusal, as `over` changes it by kind.
 */
export function megastructureFits(
  kinds: Iterable<string>,
  over: Readonly<Record<string, Partial<MegastructureFit>>> = {},
): ReadonlyMap<string, MegastructureFit> {
  return new Map(
    [...kinds].map((kind) => [
      kind,
      {
        kind,
        variant: kind,
        place: { place: "free", x: 0, y: 0 },
        refusal: null,
        host_moons: { kind: "kept" },
        with_orbital: false,
        ...over[kind],
      },
    ]),
  );
}

/**
 * The star classes Gigastructural Engineering's `giga_is_<x>_star_for_megas` triggers name, in
 * the order its completions test them. B takes Real Space's supergiants too.
 */
export const GIGA_STAR_CLASSES: readonly (readonly [string, readonly string[]])[] = [
  ["b", ["pc_b_star", "pc_m_super_star", "pc_k_super_star"]],
  ["m_giant", ["pc_m_giant_star"]],
  ["a", ["pc_a_star"]],
  ["f", ["pc_f_star"]],
  ["g", ["pc_g_star"]],
  ["k", ["pc_k_star"]],
  ["m", ["pc_m_star"]],
];

/**
 * The swaps Gigastructural Engineering's star-scaled completions write, into
 * `<prefix>_<class>_star`. Under `scaling`, one per star class as an `if`/`else_if` chain, each
 * asking that none of the earlier classes held. `o` first tests an O star whatever the flags, as
 * the Dyson Sphere, Matrioshka Brain and Star Lifter do. `basic` is the type the `else` swaps to
 * without the flag, as the Dyson Swarm's `_basic`. `skip` leaves out classes the stage itself
 * is for, as the Matrioshka Brain's G.
 */
export function gigaStarSwaps(
  prefix: string,
  {
    scaling,
    o = false,
    basic,
    skip = [],
  }: { scaling: string; o?: boolean; basic?: string; skip?: readonly string[] },
): MegastructureSwap[] {
  const swaps: MegastructureSwap[] = [];
  if (o) swaps.push(megastructureSwap(`${prefix}_o_star`, { classes: ["pc_o_star"] }));
  const earlier: string[] = [];
  for (const [star, classes] of GIGA_STAR_CLASSES) {
    if (skip.includes(star)) continue;
    swaps.push(
      megastructureSwap(`${prefix}_${star}_star`, {
        flags: [scaling],
        classes: [...classes],
        not_classes: [...earlier],
      }),
    );
    earlier.push(...classes);
  }
  if (basic !== undefined) swaps.push(megastructureSwap(basic, { no_flags: [scaling] }));
  return swaps;
}
