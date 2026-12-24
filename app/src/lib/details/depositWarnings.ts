/**
 * What the game takes away on its next month tick after a deposit edit on a colony, as the
 * sentences the planet page asks the user to confirm. The save stores no district caps, so
 * a cap is what the planet's deposits add up to, and "may" says when something else adds to it.
 */
import type { DepositTypeView } from "../../generated/DepositTypeView";
import type { PlanetPage } from "../../generated/PlanetPage";
import type { PlanetPageDeposit } from "../../generated/PlanetPageDeposit";
import { displayNameIn, readableKey, type Names } from "../names";
import { msg, t, type MessageKey } from "../i18n";

export const TERRAFORMING_NOTE: MessageKey = "details.deposit_warning.terraforming";

const DISTRICT_CAP = /^(district_\w+)_max_add$/;
const MAX_DISTRICTS = "planet_max_districts_add";

/**
 * The district types that count against another type's cap, as their definitions'
 * `shared_capacity_modifier` names it. Every other type counts against its own.
 */
const SHARED_CAP: Readonly<Record<string, string>> = {
  district_geothermal: "district_generator",
  district_photosynthesis_fields: "district_generator",
  district_melting: "district_mining",
  district_hollow_mountains: "district_mining",
  district_orchard_forests: "district_farming",
};

/** The planet classes `is_generator_district_uncapped` names: volcanic and shattered ring worlds. */
const UNCAPPED_GENERATORS = new Set(["pc_volcanic", "pc_shattered_ring_habitable"]);

/** The classes whose district set is `habitat`, which `planet_is_habitat_equivalent` checks. */
const HABITATS = new Set(["pc_habitat", "pc_crystal_habitat", "pc_warden_guardian"]);

/**
 * The zones and buildings that need one of a set of deposits, as the game's own triggers
 * check for them: `has_rare_crystals_deposit` and its siblings, the Betharian zone script,
 * the destroy triggers of the Xeno Zoo and the Shroud observatories, the Sky Mountain and
 * volcanic gas zones, and the buildings of a crashed slaver ship.
 */
const NEEDS: readonly {
  deposits: readonly string[];
  needed: readonly string[];
  /** On a habitat the trigger looks at the system's mining stations, not the planet's deposits. */
  strategic?: boolean;
}[] = [
  {
    deposits: [
      "d_crystalline_caverns",
      "d_crystal_forest",
      "d_crystal_reef",
      "d_industrial_sector",
      "d_crystaline_growths",
      "d_crystal_kraken_body",
      "d_crystal_kraken_body_bombed",
      "d_crystalline_glacier",
      "d_celestial_storm_1_mines",
      "d_celestial_storm_3_crystal",
    ],
    needed: [
      "zone_rare_crystals",
      "zone_rare_crystals_nexus",
      "zone_rare_crystals_hive",
      "building_crystal_mines",
    ],
    strategic: true,
  },
  {
    deposits: [
      "d_dust_caverns",
      "d_dust_desert",
      "d_industrial_sector",
      "d_explosive_atmosphere",
      "d_particle_storm_3_motes",
      "d_volcanic_stifling_atmosphere",
    ],
    needed: [
      "zone_volatile_motes",
      "zone_volatile_motes_nexus",
      "zone_volatile_motes_hive",
      "building_mote_harvesters",
    ],
    strategic: true,
  },
  {
    deposits: [
      "d_bubbling_swamp",
      "d_fuming_bog",
      "d_industrial_sector",
      "d_exotic_mountain",
      "d_bogplants",
      "d_toxic_god_envenomed_seas_upgraded",
    ],
    needed: [
      "zone_exotic_gases",
      "zone_exotic_gases_nexus",
      "zone_exotic_gases_hive",
      "building_gas_extractors",
    ],
    strategic: true,
  },
  {
    deposits: ["d_volcanic_fumarole"],
    needed: ["zone_exotic_gases_volcanic", "building_volcanic_gas_extractors"],
  },
  {
    deposits: ["d_betharian_deposit"],
    needed: [
      "zone_betharian",
      "zone_betharian_nexus",
      "zone_betharian_hive",
      "building_betharian_power_plant",
    ],
  },
  { deposits: ["d_alien_pets_deposit", "d_avian_reserve"], needed: ["building_xeno_zoo"] },
  { deposits: ["d_sky_mountain"], needed: ["zone_minerals_physics"] },
  {
    deposits: ["d_shroud_rift_deposit"],
    needed: [
      "building_shroud_observatory_1",
      "building_shroud_observatory_2",
      "building_shroud_observatory_3",
    ],
  },
  {
    deposits: ["d_crashed_slaver_ship"],
    needed: [
      "building_low_tech_farm",
      "building_low_tech_power_plant",
      "building_low_tech_research_lab",
      "building_low_tech_scrap_refinery",
    ],
  },
  {
    deposits: ["d_crashed_slaver_ship", "d_crashed_slaver_ship_memorial"],
    needed: ["building_low_tech_admin_hub", "building_low_tech_capital"],
  },
];

/** The deposit the page removes from a row: its last not being cleared, else its last. */
export function removalTarget(
  page: PlanetPage,
  kind: string,
  swapType: string | null,
): PlanetPageDeposit | null {
  const held = page.deposits.filter((d) => d.kind === kind && d.swap_type === swapType);
  const cleared = new Set(page.clearing.map((c) => c.deposit));
  const free = held.filter((d) => !cleared.has(d.id));
  return free[free.length - 1] ?? held[held.length - 1] ?? null;
}

/** Every localisation key the warnings name, for one read. */
export function warningNameKeys(page: PlanetPage): string[] {
  const colony = page.colony;
  return [
    ...(colony?.districts.map((d) => d.kind) ?? []),
    ...(colony?.zones ?? []),
    ...(colony?.buildings ?? []),
    ...page.clearing.flatMap((c) => c.cost.map(([resource]) => resource)),
  ];
}

function depositName(kind: string, views: ReadonlyMap<string, DepositTypeView>): string {
  return views.get(kind)?.name ?? readableKey(kind);
}

/** `district_generator` as the game names it, "Generator District", counted. */
function districts(names: Names, key: string, n: number): string {
  const name =
    names.get(key) ??
    t("details.deposit_warning.district_name", {
      name: readableKey(key.replace(/^district_/, "")),
    });
  return t("details.deposit_warning.named_count", { n, name });
}

/** What the planet's deposits add to one cap, `except` one of them. */
function depositCap(
  page: PlanetPage,
  views: ReadonlyMap<string, DepositTypeView>,
  key: string,
  except: number | null,
): number {
  let total = 0;
  for (const deposit of page.deposits) {
    if (deposit.id === except) continue;
    for (const effect of views.get(deposit.kind)?.effects ?? []) {
      if (effect.key === key) total += effect.value;
    }
  }
  return total;
}

/**
 * The districts an edit that changes caps by `changes` may cost, `before` being what the
 * deposits add to each cap now. A district type's cap is taken to be its deposits' sum: the
 * game demolishes what is built over the new sum, and "may" does so when more is built than
 * the deposits alone allow, so something else adds to the cap. The total cap depends on the
 * planet's size too, so a cut to it always "may" demolish.
 */
function capWarnings(
  page: PlanetPage,
  views: ReadonlyMap<string, DepositTypeView>,
  names: Names,
  changes: readonly { key: string; value: number }[],
  except: number | null,
): string[] {
  const colony = page.colony;
  if (colony === null) return [];
  const warnings: string[] = [];
  for (const { key, value } of changes) {
    if (value >= 0) continue;
    if (key === MAX_DISTRICTS) {
      const built = colony.districts.reduce((n, d) => n + d.level, 0);
      const n = Math.min(-value, built);
      if (n > 0) {
        warnings.push(
          t("details.deposit_warning.may_demolish", { what: msg("counts.district", { n }) }),
        );
      }
      continue;
    }
    const district = DISTRICT_CAP.exec(key)?.[1];
    if (district === undefined) continue;
    if (district === "district_generator" && UNCAPPED_GENERATORS.has(page.class)) continue;
    const pooled = colony.districts.filter((d) => (SHARED_CAP[d.kind] ?? d.kind) === district);
    const built = pooled.reduce((n, d) => n + d.level, 0);
    const before = depositCap(page, views, key, null);
    const after = depositCap(page, views, key, except) + (except === null ? value : 0);
    const n = Math.min(-value, built - Math.max(after, 0));
    if (n <= 0) continue;
    const what =
      pooled.length === 1 ? districts(names, pooled[0].kind, n) : t("counts.district", { n });
    warnings.push(
      t(
        built <= before
          ? "details.deposit_warning.demolishes"
          : "details.deposit_warning.may_demolish",
        { what },
      ),
    );
  }
  return warnings;
}

/** "750 Energy Credits and 250 Minerals". */
function costText(cost: readonly [string, number][], names: Names): string {
  return cost
    .map(([resource, n]) =>
      t("details.deposit_warning.cost_item", { amount: n, name: displayNameIn(names, resource) }),
    )
    .reduce((all, item) => t("details.deposit.and", { first: all, second: item }));
}

/** What removing `deposit` from the page's planet costs the colony, one sentence each. */
export function removalWarnings(
  page: PlanetPage,
  deposit: PlanetPageDeposit,
  views: ReadonlyMap<string, DepositTypeView>,
  names: Names,
): string[] {
  const name = depositName(deposit.kind, views);
  const warnings: string[] = [];
  const clearing = page.clearing.find((c) => c.deposit === deposit.id);
  if (clearing !== undefined) {
    const spent =
      clearing.cost.length === 0
        ? t("details.deposit_warning.resources")
        : costText(clearing.cost, names);
    warnings.push(t("details.deposit_warning.being_cleared", { name, spent }));
  }
  const lost = (views.get(deposit.kind)?.effects ?? []).map((e) => ({
    key: e.key,
    value: -e.value,
  }));
  warnings.push(...capWarnings(page, views, names, lost, deposit.id));
  const colony = page.colony;
  if (colony === null) return warnings;
  const left = new Set(page.deposits.filter((d) => d.id !== deposit.id).map((d) => d.kind));
  const built = new Set([...colony.zones, ...colony.buildings]);
  const warned = new Set<string>();
  const habitat = HABITATS.has(page.class);
  for (const need of NEEDS) {
    if (need.strategic === true && habitat) continue;
    if (!need.deposits.includes(deposit.kind)) continue;
    if (need.deposits.some((kind) => left.has(kind))) continue;
    for (const key of need.needed) {
      if (!built.has(key) || warned.has(key)) continue;
      warned.add(key);
      warnings.push(
        t("details.deposit_warning.needs", { building: displayNameIn(names, key), name }),
      );
    }
  }
  return warnings;
}

/** What adding a deposit of type `kind` to the page's planet costs the colony. */
export function addWarnings(
  page: PlanetPage,
  kind: string,
  views: ReadonlyMap<string, DepositTypeView>,
  names: Names,
): string[] {
  const effects = views.get(kind)?.effects ?? [];
  return capWarnings(page, views, names, effects, null);
}
