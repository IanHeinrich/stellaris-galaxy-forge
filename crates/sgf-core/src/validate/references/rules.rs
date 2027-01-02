//! The check of each row of [`super::RULES`], one function per rule.

use std::collections::{BTreeSet, HashMap, HashSet};

use crate::format::save::alloc;
use crate::keys;
use crate::message::{Message, MessageList};
use crate::validate::links::place;

use super::Findings;
use super::read::{Fleet, Holder, Kind, Owner, Ref, Save};
use super::table::Held;

fn path(keys: &[&str]) -> String {
    keys.join(".")
}

fn origin() -> String {
    path(&[keys::COORDINATE, keys::ORIGIN])
}

fn fleet_origin() -> String {
    path(&[keys::MOVEMENT_MANAGER, keys::COORDINATE, keys::ORIGIN])
}

fn system(id: u32) -> Ref {
    Ref::new(Kind::SYSTEM, id)
}

fn planet(id: u32) -> Ref {
    Ref::new(Kind::PLANET, id)
}

/// System ids run from 0 with no gap, a tombstone counting as an entry. Each run of missing
/// ids is one finding.
pub(super) fn system_ids_dense(f: &mut Findings) {
    let ids: BTreeSet<u32> = f.save.systems.entries.iter().map(|&(id, _)| id).collect();
    let Some(&last) = ids.last() else {
        return;
    };
    let mut next = 0;
    for id in ids {
        if id > next {
            let message = match id - next {
                1 => Message::new("validation.references.system_gap"),
                _ => Message::new("validation.references.system_gap_range")
                    .arg("to", (id - 1).to_string()),
            };
            let message = message
                .arg("id", next.to_string())
                .arg("last", last.to_string());
            f.push(message, &[]);
        }
        next = id.saturating_add(1);
    }
}

/// A `clusters` entry's `objects` are live systems.
pub(super) fn cluster_objects_live(f: &mut Findings) {
    let save = f.save;
    for (at, objects) in save.clusters.iter().enumerate() {
        let cluster = Ref::new(Kind::Cluster, crate::as_u32(at));
        for &s in objects.iter().filter(|&&s| !save.systems.has(s)) {
            f.missing(cluster, const { place("clusters/[]/objects") }, system(s));
        }
    }
}

/// A colony stands on a live planet.
pub(super) fn colony_planet_live(f: &mut Findings) {
    let save = f.save;
    let Some(colonies) = &save.colonies else {
        return;
    };
    for (c, colony) in colonies.iter() {
        if let Some(p) = colony.planet.filter(|&p| !save.planets.has(p)) {
            f.missing(
                Ref::new(Kind::COLONY, c),
                const { place("colony/#/carrier/reference") },
                planet(p),
            );
        }
    }
}

/// The planet a colony stands on names that colony. The game plays on with a planet that
/// names none, and the colony's stability collapses.
pub(super) fn colony_planet_names_back(f: &mut Findings) {
    let save = f.save;
    let Some(colonies) = &save.colonies else {
        return;
    };
    for (c, colony) in colonies.iter() {
        let Some((p, on)) = colony.planet.and_then(|p| Some((p, save.planets.get(p)?))) else {
            continue;
        };
        if on.colony != Some(c) {
            let message = match on.colony {
                Some(other) => Message::new("validation.references.colony_other")
                    .arg("other", Ref::new(Kind::COLONY, other).text()),
                None => Message::new("validation.references.colony_unnamed"),
            };
            let colony = Ref::new(Kind::COLONY, c);
            let message = message
                .arg("colony", colony.text())
                .arg("planet", planet(p).text());
            f.push(message, &[colony]);
        }
    }
}

/// A fleet that stands still stands in a live system.
pub(super) fn idle_fleet_system_live(f: &mut Findings) {
    let save = f.save;
    for (id, fleet) in save.fleets.iter() {
        if let Some(o) = fleet.origin.filter(|&o| fleet.idle && !save.systems.has(o)) {
            f.missing(
                Ref::new(Kind::FLEET, id),
                const { place("fleet/#/movement_manager/coordinate/origin") },
                system(o),
            );
        }
    }
}

/// A starbase's station ship is live.
pub(super) fn starbase_station_live(f: &mut Findings) {
    let save = f.save;
    for (id, starbase) in save.starbases.iter() {
        if let Some(ship) = starbase.station.filter(|&s| !save.ships.has(s)) {
            f.missing(
                Ref::new(Kind::STARBASE, id),
                const { place("starbase_mgr/starbases/#/station") },
                Ref::new(Kind::SHIP, ship),
            );
        }
    }
}

/// A megastructure row stands in a live system.
pub(super) fn megastructure_system_live(f: &mut Findings) {
    let save = f.save;
    for (id, row) in save.megastructures.iter() {
        if let Some(o) = row.origin.filter(|&o| !save.systems.has(o)) {
            f.missing(
                Ref::new(Kind::MEGASTRUCTURE, id),
                const { place("megastructures/#/coordinate/origin") },
                system(o),
            );
        }
    }
}

/// The system a megastructure row stands in lists it, unless the row is killed.
pub(super) fn megastructure_listed_by_system(f: &mut Findings) {
    let save = f.save;
    for (id, row) in save.megastructures.iter().filter(|(_, row)| !row.killed) {
        let Some((o, at)) = row.origin.and_then(|o| Some((o, save.systems.get(o)?))) else {
            continue;
        };
        if !at.megastructures.contains(&id) {
            let holder = Ref::new(Kind::MEGASTRUCTURE, id);
            f.unlisted(holder, &origin(), system(o), keys::MEGASTRUCTURES);
        }
    }
}

/// A system's `bypasses` are live rows.
pub(super) fn system_bypasses_live(f: &mut Findings) {
    let save = f.save;
    for (s, at) in save.systems.iter() {
        for &b in at.bypasses.iter().filter(|&&b| !save.bypasses.has(b)) {
            f.missing(
                system(s),
                const { place("galactic_object/#/bypasses") },
                Ref::new(Kind::BYPASS, b),
            );
        }
    }
}

/// A bypass whose owning row is gone is not left behind on its own.
pub(super) fn stray_bypass(f: &mut Findings) {
    bypass_listed_by_a_system(f, true);
}

/// A bypass whose owning row stands is in some system's `bypasses`. The game fills that
/// list in on load.
pub(super) fn owned_bypass_listed(f: &mut Findings) {
    bypass_listed_by_a_system(f, false);
}

fn bypass_listed_by_a_system(f: &mut Findings, stray: bool) {
    let save = f.save;
    let listed: HashSet<u32> = save
        .systems
        .iter()
        .flat_map(|(_, at)| at.bypasses.iter().copied())
        .collect();
    for (b, bypass) in save.bypasses.iter().filter(|(b, _)| !listed.contains(b)) {
        let owned = match bypass.owner {
            Owner::Megastructure(m) => save.megastructures.has(m),
            Owner::Wormhole(w) => save.wormholes.has(w),
            Owner::Other => true,
        };
        if owned == stray {
            continue;
        }
        f.orphan(Ref::new(Kind::BYPASS, b), Kind::SYSTEM, keys::BYPASSES);
    }
}

/// A natural wormhole stands in a live system.
pub(super) fn wormhole_system_live(f: &mut Findings) {
    let save = f.save;
    for (id, row) in save.wormholes.iter() {
        if let Some(o) = row.origin.filter(|&o| !save.systems.has(o)) {
            f.missing(
                Ref::new(Kind::WORMHOLE, id),
                const { place("natural_wormholes/#/coordinate/origin") },
                system(o),
            );
        }
    }
}

/// The live system a natural wormhole stands in lists it.
pub(super) fn wormhole_listed_by_system(f: &mut Findings) {
    let save = f.save;
    for (id, row) in save.wormholes.iter() {
        let Some((o, at)) = row.origin.and_then(|o| Some((o, save.systems.get(o)?))) else {
            continue;
        };
        if !at.natural_wormholes.contains(&id) {
            let holder = Ref::new(Kind::WORMHOLE, id);
            f.unlisted(holder, &origin(), system(o), keys::NATURAL_WORMHOLES);
        }
    }
}

/// No table holds an id twice.
pub(super) fn ids_unique(f: &mut Findings) {
    for (kind, entries) in f.save.id_tables() {
        let mut seen = HashSet::new();
        let mut twice = BTreeSet::new();
        for &(id, _) in entries {
            if !seen.insert(id) {
                twice.insert(id);
            }
        }
        for id in twice {
            let message = Message::new("validation.references.duplicate_id")
                .arg("table", kind.path())
                .arg("id", id.to_string());
            f.push(message, &[Ref::new(kind, id)]);
        }
    }
}

/// The tables the game was seen to crash on with two live entries in one slot.
const SLOT_CRASHES: [Kind; 3] = [Kind::PLANET, Kind::DEPOSIT, Kind::MEGASTRUCTURE];

/// No two live entries stand in one slot of a table the game crashes on.
pub(super) fn crash_slots_unique(f: &mut Findings) {
    live_slots_of(f, |kind| SLOT_CRASHES.contains(&kind));
}

/// No two live entries stand in one slot of any other table.
pub(super) fn live_slots_unique(f: &mut Findings) {
    live_slots_of(f, |kind| !SLOT_CRASHES.contains(&kind));
}

fn live_slots_of(f: &mut Findings, tables: impl Fn(Kind) -> bool) {
    for (kind, entries) in f.save.id_tables() {
        if !tables(kind) {
            continue;
        }
        let live: BTreeSet<u32> = entries
            .iter()
            .filter(|&&(_, live)| live)
            .map(|&(id, _)| id)
            .collect();
        for ids in alloc::shared_slots(live) {
            let message = Message::new("validation.references.shared_slot")
                .arg("table", kind.path())
                .arg("ids", MessageList::and(ids.iter().map(u32::to_string)));
            let about: Vec<Ref> = ids.iter().map(|&id| Ref::new(kind, id)).collect();
            f.push(message, &about);
        }
    }
}

/// `last_created_system` is null, or no lower than the highest system id.
pub(super) fn system_counter(f: &mut Findings) {
    let highest = f.save.systems.entries.iter().map(|&(id, _)| id).max();
    if let (Some(counter), Some(highest)) = (f.save.system_counter, highest)
        && counter < highest
    {
        let message = Message::new("validation.references.counter")
            .arg("counter", counter.to_string())
            .arg("highest", highest.to_string());
        f.push(message, &[]);
    }
}

/// A system's `planet=` lines name live planets.
pub(super) fn system_planets_live(f: &mut Findings) {
    let save = f.save;
    for (s, at) in save.systems.iter() {
        for &p in at.planets.iter().filter(|&&p| !save.planets.has(p)) {
            f.missing(
                system(s),
                const { place("galactic_object/#/planet") },
                planet(p),
            );
        }
    }
}

/// A live planet is listed by one system, the one its `coordinate.origin` names.
pub(super) fn planet_listed_once(f: &mut Findings) {
    let save = f.save;
    let mut listers: HashMap<u32, Vec<u32>> = HashMap::new();
    for (s, at) in save.systems.iter() {
        for &p in &at.planets {
            listers.entry(p).or_default().push(s);
        }
    }
    for (p, body) in save.planets.iter() {
        match listers.get(&p).map(Vec::as_slice).unwrap_or_default() {
            [] => match body.origin.map(|o| (o, save.systems.held(o))) {
                Some((o, Held::Read(_))) => {
                    f.unlisted(planet(p), &origin(), system(o), keys::PLANET);
                }
                // That one may list it.
                Some((_, Held::Unread)) => {}
                Some((_, Held::Missing)) | None => {
                    f.orphan(planet(p), Kind::SYSTEM, keys::PLANET);
                }
            },
            &[s] => {
                if body.origin != Some(s) {
                    let other = body.origin.map(system);
                    f.disagree(system(s), keys::PLANET, planet(p), &origin(), other);
                }
            }
            many => {
                let holders: Vec<Ref> = many.iter().map(|&s| system(s)).collect();
                f.listed_twice(planet(p), &holders, keys::PLANET);
            }
        }
    }
}

/// A moon's parent lists it in `moons`.
pub(super) fn moon_listed_by_parent(f: &mut Findings) {
    let save = f.save;
    for (p, body) in save.planets.iter() {
        let Some((m, parent)) = body.moon_of.and_then(|m| Some((m, save.planets.get(m)?))) else {
            continue;
        };
        if !parent.moons.contains(&p) {
            f.unlisted(planet(p), keys::MOON_OF, planet(m), keys::MOONS);
        }
    }
}

/// A moon stands in its parent's system.
pub(super) fn moon_same_system(f: &mut Findings) {
    let save = f.save;
    for (p, body) in save.planets.iter() {
        let Some((m, parent)) = body.moon_of.and_then(|m| Some((m, save.planets.get(m)?))) else {
            continue;
        };
        if parent.origin != body.origin {
            let other = parent.origin.map(system);
            f.disagree(planet(p), keys::MOON_OF, planet(m), &origin(), other);
        }
    }
}

/// A live body in a planet's `moons` names that planet in `moon_of`. A dead one is left
/// alone: the game plays on with it.
pub(super) fn moons_name_back(f: &mut Findings) {
    let save = f.save;
    for (p, body) in save.planets.iter() {
        for &m in &body.moons {
            let Some(moon) = save.planets.get(m) else {
                continue;
            };
            if moon.moon_of != Some(p) {
                let other = moon.moon_of.map(planet);
                f.disagree(planet(p), keys::MOONS, planet(m), keys::MOON_OF, other);
            }
        }
    }
}

/// A planet's `deposits` are live deposits it holds. A killed deposit is left alone.
pub(super) fn planet_deposits_agree(f: &mut Findings) {
    let save = f.save;
    for (p, body) in save.planets.iter() {
        for &d in &body.deposits {
            let deposit = Ref::new(Kind::DEPOSIT, d);
            let held = match save.deposits.held(d) {
                Held::Read(held) => held,
                Held::Unread => continue,
                Held::Missing => {
                    f.missing(
                        planet(p),
                        const { place("planets/planet/#/deposits") },
                        deposit,
                    );
                    continue;
                }
            };
            if held.killed || held.holder == Holder::Planet(p) {
                continue;
            }
            let other = match held.holder {
                Holder::Planet(x) => Some(planet(x)),
                Holder::Other | Holder::None => None,
            };
            f.disagree(planet(p), keys::DEPOSITS, deposit, held.holder_key, other);
        }
    }
}

/// The live planet a deposit names as its holder lists it.
pub(super) fn deposit_listed_by_holder(f: &mut Findings) {
    let save = f.save;
    for (d, held) in save.deposits.iter().filter(|(_, held)| !held.killed) {
        let Holder::Planet(p) = held.holder else {
            continue;
        };
        if save
            .planets
            .get(p)
            .is_some_and(|body| !body.deposits.contains(&d))
        {
            let deposit = Ref::new(Kind::DEPOSIT, d);
            f.unlisted(deposit, held.holder_key, planet(p), keys::DEPOSITS);
        }
    }
}

/// A system's `fleet_presence` names live fleets that stand in it.
pub(super) fn fleet_presence_agrees(f: &mut Findings) {
    let save = f.save;
    for (s, at) in save.systems.iter() {
        for &id in &at.fleet_presence {
            let fleet = Ref::new(Kind::FLEET, id);
            match save.fleets.held(id) {
                Held::Missing => f.missing(
                    system(s),
                    const { place("galactic_object/#/fleet_presence") },
                    fleet,
                ),
                Held::Read(row) if row.origin != Some(s) => {
                    let other = row.origin.map(system);
                    f.disagree(
                        system(s),
                        keys::FLEET_PRESENCE,
                        fleet,
                        &fleet_origin(),
                        other,
                    );
                }
                Held::Read(_) | Held::Unread => {}
            }
        }
    }
}

/// A fleet standing still is in its system's `fleet_presence`.
pub(super) fn idle_fleet_in_presence(f: &mut Findings) {
    let save = f.save;
    for (id, fleet) in save.fleets.iter().filter(|(_, fleet)| fleet.idle) {
        let Some((o, at)) = fleet.origin.and_then(|o| Some((o, save.systems.get(o)?))) else {
            continue;
        };
        if !at.fleet_presence.contains(&id) {
            let holder = Ref::new(Kind::FLEET, id);
            f.unlisted(holder, &fleet_origin(), system(o), keys::FLEET_PRESENCE);
        }
    }
}

/// Whether `fleet` names ships and none of them is live, which the game crashes on.
fn all_ships_gone(save: &Save, fleet: &Fleet) -> bool {
    !fleet.ships.is_empty() && !fleet.ships.iter().any(|&s| save.ships.has(s))
}

/// A fleet that names ships has a live one among them.
pub(super) fn fleet_has_a_ship(f: &mut Findings) {
    let save = f.save;
    for (id, fleet) in save.fleets.iter() {
        if !all_ships_gone(save, fleet) {
            continue;
        }
        let holder = Ref::new(Kind::FLEET, id);
        let ships = fleet.ships.iter().map(|&s| Ref::new(Kind::SHIP, s).text());
        let message = Message::new("validation.references.fleet_ships_gone")
            .arg("fleet", holder.text())
            .arg("ships", MessageList::and(ships));
        f.push(message, &[holder]);
    }
}

/// A fleet's `ships` are live ships that name it. A fleet with none left is
/// [`fleet_has_a_ship`]'s.
pub(super) fn fleet_ships_agree(f: &mut Findings) {
    let save = f.save;
    for (id, fleet) in save.fleets.iter() {
        if all_ships_gone(save, fleet) {
            continue;
        }
        let holder = Ref::new(Kind::FLEET, id);
        for &s in &fleet.ships {
            let ship = Ref::new(Kind::SHIP, s);
            match save.ships.held(s) {
                Held::Missing => f.missing(holder, const { place("fleet/#/ships") }, ship),
                Held::Read(row) if row.fleet != Some(id) => {
                    let other = row.fleet.map(|o| Ref::new(Kind::FLEET, o));
                    f.disagree(holder, keys::SHIPS, ship, keys::FLEET, other);
                }
                Held::Read(_) | Held::Unread => {}
            }
        }
    }
}

/// The live fleet a ship names lists it.
pub(super) fn ship_listed_by_fleet(f: &mut Findings) {
    let save = f.save;
    for (s, ship) in save.ships.iter() {
        let Some((id, fleet)) = ship.fleet.and_then(|id| Some((id, save.fleets.get(id)?))) else {
            continue;
        };
        if !fleet.ships.contains(&s) {
            let holder = Ref::new(Kind::SHIP, s);
            f.unlisted(holder, keys::FLEET, Ref::new(Kind::FLEET, id), keys::SHIPS);
        }
    }
}

/// No two systems list one starbase.
pub(super) fn starbase_listed_once(f: &mut Findings) {
    let mut listers: Vec<(u32, Vec<u32>)> = Vec::new();
    let mut at: HashMap<u32, usize> = HashMap::new();
    for (s, system) in f.save.systems.iter() {
        for &b in &system.starbases {
            let slot = *at.entry(b).or_insert_with(|| {
                listers.push((b, Vec::new()));
                listers.len() - 1
            });
            listers[slot].1.push(s);
        }
    }
    for (b, by) in listers.into_iter().filter(|(_, by)| by.len() > 1) {
        let holders: Vec<Ref> = by.into_iter().map(system).collect();
        f.listed_twice(Ref::new(Kind::STARBASE, b), &holders, keys::STARBASES);
    }
}

/// A system's `ambient_object` are live objects that stand in it.
pub(super) fn system_ambient_objects(f: &mut Findings) {
    let save = f.save;
    for (s, at) in save.systems.iter() {
        for &a in &at.ambient_objects {
            let object = Ref::new(Kind::AMBIENT_OBJECT, a);
            match save.ambient_objects.held(a) {
                Held::Missing => f.missing(
                    system(s),
                    const { place("galactic_object/#/ambient_object") },
                    object,
                ),
                Held::Read(row) if row.origin != Some(s) => {
                    let other = row.origin.map(system);
                    f.disagree(system(s), keys::AMBIENT_OBJECT, object, &origin(), other);
                }
                Held::Read(_) | Held::Unread => {}
            }
        }
    }
}

/// A system's `orbital_line` are live lines.
pub(super) fn system_orbital_lines(f: &mut Findings) {
    let save = f.save;
    let Some(lines) = &save.orbital_lines else {
        return;
    };
    for (s, at) in save.systems.iter() {
        for &l in at.orbital_lines.iter().filter(|&&l| !lines.has(l)) {
            f.missing(
                system(s),
                const { place("galactic_object/#/orbital_line") },
                Ref::new(Kind::ORBITAL_LINE, l),
            );
        }
    }
}

/// A system's `colonies` are live colonies on its planets.
pub(super) fn system_colonies(f: &mut Findings) {
    let save = f.save;
    let Some(colonies) = &save.colonies else {
        return;
    };
    for (s, at) in save.systems.iter() {
        for &c in &at.colonies {
            let colony = Ref::new(Kind::COLONY, c);
            let row = match colonies.held(c) {
                Held::Read(row) => row,
                Held::Unread => continue,
                Held::Missing => {
                    f.missing(
                        system(s),
                        const { place("galactic_object/#/colonies") },
                        colony,
                    );
                    continue;
                }
            };
            let Some(body) = row.planet.and_then(|p| save.planets.get(p)) else {
                continue;
            };
            if body.origin != Some(s) {
                let back = path(&[
                    keys::CARRIER,
                    keys::REFERENCE,
                    keys::COORDINATE,
                    keys::ORIGIN,
                ]);
                f.disagree(
                    system(s),
                    keys::COLONIES,
                    colony,
                    &back,
                    body.origin.map(system),
                );
            }
        }
    }
}

/// A system's `natural_wormholes` are live rows.
pub(super) fn system_wormholes_live(f: &mut Findings) {
    let save = f.save;
    for (s, at) in save.systems.iter() {
        for &w in at
            .natural_wormholes
            .iter()
            .filter(|&&w| !save.wormholes.has(w))
        {
            f.missing(
                system(s),
                const { place("galactic_object/#/natural_wormholes") },
                Ref::new(Kind::WORMHOLE, w),
            );
        }
    }
}

/// A nebula's `galactic_object` lines name live systems.
pub(super) fn nebula_systems_live(f: &mut Findings) {
    let save = f.save;
    for (at, members) in save.nebulae.iter().enumerate() {
        let nebula = Ref::new(Kind::Nebula, crate::as_u32(at));
        for &s in members.iter().filter(|&&s| !save.systems.has(s)) {
            f.missing(nebula, const { place("nebula/galactic_object") }, system(s));
        }
    }
}

/// A system's `sector` is a live sector that lists it.
pub(super) fn system_sector_agrees(f: &mut Findings) {
    let save = f.save;
    for (s, at) in save.systems.iter() {
        let Some(x) = at.sector else {
            continue;
        };
        let sector = Ref::new(Kind::SECTOR, x);
        match save.sectors.held(x) {
            Held::Missing => f.missing(
                system(s),
                const { place("galactic_object/#/sector") },
                sector,
            ),
            Held::Read(row) if !row.systems.contains(&s) => {
                f.unlisted(system(s), keys::SECTOR, sector, keys::SYSTEMS);
            }
            Held::Read(_) | Held::Unread => {}
        }
    }
}

/// A sector's `systems` are live systems that name it.
pub(super) fn sector_systems_agree(f: &mut Findings) {
    let save = f.save;
    for (x, sector) in save.sectors.iter() {
        let holder = Ref::new(Kind::SECTOR, x);
        for &s in &sector.systems {
            match save.systems.held(s) {
                Held::Missing => f.missing(holder, const { place("sectors/#/systems") }, system(s)),
                Held::Read(at) if at.sector != Some(x) => {
                    let other = at.sector.map(|o| Ref::new(Kind::SECTOR, o));
                    f.disagree(holder, keys::SYSTEMS, system(s), keys::SECTOR, other);
                }
                Held::Read(_) | Held::Unread => {}
            }
        }
    }
}

/// The row that owns a bypass is live and names it back.
pub(super) fn bypass_owners_agree(f: &mut Findings) {
    let save = f.save;
    let owner = path(&[keys::OWNER, keys::ID]);
    for (b, bypass) in save.bypasses.iter() {
        let holder = Ref::new(Kind::BYPASS, b);
        let (row, named) = match bypass.owner {
            Owner::Megastructure(m) => (
                Ref::new(Kind::MEGASTRUCTURE, m),
                save.megastructures.held(m).map(|row| &row.bypass),
            ),
            Owner::Wormhole(w) => (
                Ref::new(Kind::WORMHOLE, w),
                save.wormholes.held(w).map(|row| &row.bypass),
            ),
            Owner::Other => continue,
        };
        match named {
            Held::Missing => f.missing(holder, const { place("bypasses/#/owner/id") }, row),
            Held::Read(&named) if named != Some(b) => {
                let other = named.map(|o| Ref::new(Kind::BYPASS, o));
                f.disagree(holder, &owner, row, keys::BYPASS, other);
            }
            Held::Read(_) | Held::Unread => {}
        }
    }
}

/// A megastructure row's `bypass` is a live bypass it owns.
pub(super) fn megastructure_bypass_agrees(f: &mut Findings) {
    let save = f.save;
    for (m, row) in save.megastructures.iter() {
        let Some(b) = row.bypass else {
            continue;
        };
        let holder = Ref::new(Kind::MEGASTRUCTURE, m);
        let bypass = Ref::new(Kind::BYPASS, b);
        match save.bypasses.held(b).map(|bypass| &bypass.owner) {
            Held::Missing => f.missing(holder, const { place("megastructures/#/bypass") }, bypass),
            Held::Unread => {}
            Held::Read(&Owner::Megastructure(owner)) if owner == m => {}
            Held::Read(&owner) => {
                let other = match owner {
                    Owner::Megastructure(o) => Some(Ref::new(Kind::MEGASTRUCTURE, o)),
                    Owner::Wormhole(o) => Some(Ref::new(Kind::WORMHOLE, o)),
                    Owner::Other => None,
                };
                let back = path(&[keys::OWNER, keys::ID]);
                f.disagree(holder, keys::BYPASS, bypass, &back, other);
            }
        }
    }
}

/// A natural wormhole's `bypass` is live.
pub(super) fn wormhole_bypass_live(f: &mut Findings) {
    let save = f.save;
    for (w, row) in save.wormholes.iter() {
        if let Some(b) = row.bypass.filter(|&b| !save.bypasses.has(b)) {
            let holder = Ref::new(Kind::WORMHOLE, w);
            f.missing(
                holder,
                const { place("natural_wormholes/#/bypass") },
                Ref::new(Kind::BYPASS, b),
            );
        }
    }
}

/// A bypass's `linked_to` is a live bypass linked back to it.
pub(super) fn bypass_links_agree(f: &mut Findings) {
    let save = f.save;
    for (b, bypass) in save.bypasses.iter() {
        let Some(l) = bypass.linked_to else {
            continue;
        };
        let holder = Ref::new(Kind::BYPASS, b);
        let linked = Ref::new(Kind::BYPASS, l);
        match save.bypasses.held(l) {
            Held::Missing => f.missing(holder, const { place("bypasses/#/linked_to") }, linked),
            Held::Read(other) if other.linked_to != Some(b) => {
                let back = other.linked_to.map(|o| Ref::new(Kind::BYPASS, o));
                f.disagree(holder, keys::LINKED_TO, linked, keys::LINKED_TO, back);
            }
            Held::Read(_) | Held::Unread => {}
        }
    }
}

/// A planet's `owner` and `controller` are live countries.
pub(super) fn planet_owners_live(f: &mut Findings) {
    let save = f.save;
    for (p, body) in save.planets.iter() {
        for (at, country) in [
            (const { place("planets/planet/#/owner") }, body.owner),
            (
                const { place("planets/planet/#/controller") },
                body.controller,
            ),
        ] {
            if let Some(c) = country.filter(|&c| !save.countries.has(c)) {
                f.missing(planet(p), at, Ref::new(Kind::COUNTRY, c));
            }
        }
    }
}

/// A planet's owner lists it in `owned_planets`: its colony where the save has colonies,
/// the planet itself before.
pub(super) fn owner_lists_planet(f: &mut Findings) {
    let save = f.save;
    for (p, body) in save.planets.iter() {
        let Some((c, country)) = body.owner.and_then(|c| Some((c, save.countries.get(c)?))) else {
            continue;
        };
        let listed = match save.colonies {
            Some(_) => body.colony,
            None => Some(p),
        };
        if !listed.is_some_and(|id| country.owned_planets.contains(&id)) {
            let owner = Ref::new(Kind::COUNTRY, c);
            f.unlisted(planet(p), keys::OWNER, owner, keys::OWNED_PLANETS);
        }
    }
}

/// A country's owned fleets and megastructures are live.
pub(super) fn country_lists_live(f: &mut Findings) {
    let save = f.save;
    for (c, country) in save.countries.iter() {
        let holder = Ref::new(Kind::COUNTRY, c);
        for &id in country
            .owned_fleets
            .iter()
            .filter(|&&id| !save.fleets.has(id))
        {
            f.missing(
                holder,
                const { place("country/#/fleets_manager/owned_fleets/[]/fleet") },
                Ref::new(Kind::FLEET, id),
            );
        }
        for &id in country
            .owned_megastructures
            .iter()
            .filter(|&&id| !save.megastructures.has(id))
        {
            f.missing(
                holder,
                const { place("country/#/owned_megastructures") },
                Ref::new(Kind::MEGASTRUCTURE, id),
            );
        }
    }
}

/// A planet's `shipclass_orbital_station` is a live fleet.
pub(super) fn planet_station_live(f: &mut Findings) {
    let save = f.save;
    for (p, body) in save.planets.iter() {
        if let Some(id) = body.station.filter(|&id| !save.fleets.has(id)) {
            f.missing(
                planet(p),
                const { place("planets/planet/#/shipclass_orbital_station") },
                Ref::new(Kind::FLEET, id),
            );
        }
    }
}
