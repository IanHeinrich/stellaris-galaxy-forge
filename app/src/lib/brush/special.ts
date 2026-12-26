import type { CountryNode } from "../../generated/CountryNode";
import type { SystemNode } from "../../generated/SystemNode";
import { isLClusterSystem } from "../guides";
import { isSpawnPoint } from "../scenario/spawn";

/**
 * Whether an eraser should leave `system` alone unless told otherwise: it has an initializer
 * (guardians, enclaves, fallen empires, marauders, landmarks, homes), or a role of its own.
 */
export function isSpecialSystem(system: SystemNode): boolean {
  return system.initializer !== "" || hasSpecialRole(system);
}

/**
 * Whether `system` has a role of its own, whatever initializer it names: it is a spawn point
 * (`isSpawnPoint`: a weight, a weighted modifier or a Paint a Galaxy seat) or names a
 * `spawn_design`, has a marauder role, anchors a fallen empire zone, carries Paint a Galaxy
 * custom connection flags, is one end of a wormhole pair, has bypasses (gateways, wormholes,
 * L-gates), or belongs to the L-Cluster. A save names an initializer for every system, so this
 * is what marks one out there.
 */
export function hasSpecialRole(system: SystemNode): boolean {
  return (
    isSpawnPoint(system) ||
    system.spawn_design !== null ||
    system.marauder !== null ||
    system.fe_zone !== null ||
    system.fe_link.custom ||
    system.fe_link.to.length > 0 ||
    system.wormhole_pair !== null ||
    system.bypass_ids.length > 0 ||
    isLClusterSystem(system)
  );
}

/** The systems empires call home: each country's capital, and a scenario's marked home systems. */
export function homeSystems(
  systems: Iterable<SystemNode>,
  countries: Iterable<CountryNode>,
): Set<number> {
  const homes = new Set<number>();
  for (const c of countries) if (c.capital_system !== null) homes.add(c.capital_system);
  for (const s of systems) if (s.home_system === true) homes.add(s.id);
  return homes;
}
