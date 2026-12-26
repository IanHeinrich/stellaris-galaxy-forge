//! What the save's tables say about one system, extracted from the bytes.
//!
//! Save keys are kept as written (`d_energy_5`, `pc_continental`); turning them into what
//! the UI shows is [`super::resolve`]'s job.

use std::collections::{HashMap, HashSet};

use super::fleets::{ShipSizes, fleet_summary};
use crate::cst::Node;
use crate::document::Document;
use crate::emit::system::RING_FLAG;
use crate::entity::facts;
use crate::entity::facts::planet::{BodyRole, PlanetFacts};
use crate::entity::views::EntityKind;
use crate::format::save::added::{each_row, row};
use crate::format::save::galaxy::bodies::planet_ids;
use crate::format::save::galaxy::bypasses::readable_wormholes;
use crate::format::save::galaxy::fleets;
use crate::format::save::galaxy::starbases::{station_fleet, station_ship};
use crate::format::save::system_spec::BeltSpec;
use crate::format::save::{dig_sites, orbital_lines, read_spec};
use crate::format::save::{planet_statement, system_statement};
use crate::keys;
use crate::overlay::Anchor;
use crate::projections::galaxy::{GalaxyGraph, ProjectionError, Skipped, StarClasses};
use crate::projections::name::NameTemplate;
use crate::projections::read::{self, RawCountry, current_entity};
use crate::validate::links::Table;
use crate::views::Flag;
use crate::views::details::{
    ArchaeologySite, FleetSummary, MegastructureSummary, OrbitLine, WormholeSummary,
};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct RawSystemDetails {
    /// In file order.
    pub planets: Vec<RawPlanet>,
    /// Every starbase the system lists, in file order; the first is the primary one
    /// (a citadel ahead of its deep-space citadels).
    pub starbases: Vec<RawStarbase>,
    /// The system's `fleet_presence`, in file order.
    pub fleets: Vec<FleetSummary>,
    pub megastructures: Vec<MegastructureSummary>,
    pub sites: Vec<ArchaeologySite>,
    /// The system's `asteroid_belts`, in order.
    pub belts: Vec<BeltSpec>,
    pub inner_radius: Option<f64>,
    /// The system's `natural_wormholes` entries, in file order.
    pub wormholes: Vec<WormholeSummary>,
    /// The orbit lines the system lists that the table holds, in the list's order.
    pub orbit_lines: Vec<OrbitLine>,
    /// The first body the system lists, which it is centred on.
    pub primary: Option<u32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RawPlanet {
    pub id: u32,
    pub class: String,
    pub name: NameTemplate,
    pub name_key: String,
    pub colonised: bool,
    /// `colony`: the colony on it, which a `country.capital` names.
    pub colony: Option<u32>,
    pub capital: bool,
    pub owner: Option<u32>,
    /// The role is [`BodyRole::Moon`].
    pub moon: bool,
    pub role: BodyRole,
    pub pre_ftl: bool,
    pub size: Option<u32>,
    /// `orbit`: the radius around the star, or around the planet a moon orbits.
    pub orbit: Option<f64>,
    /// `moon_of`, kept even when the save no longer holds that planet.
    pub parent: Option<u32>,
    /// `coordinate` x/y, relative to the system's centre.
    pub at: Option<(f64, f64)>,
    /// The ring bit of `binary_flags`.
    pub ring: bool,
    /// Deposit key → count, in order of first appearance. A colony's deposits are
    /// planetary features and blockers; the resolver decides what each key yields.
    pub deposits: Vec<(String, u32)>,
    /// `colony.<id>.num_sapient_pops`, zero on an uncolonised planet.
    pub pops: u32,
    /// The modifier names of the planet's permanent `timed_modifier` items (negative `days`):
    /// the shape a terraforming candidate modifier is written in, whatever the planet's
    /// class now says.
    pub permanent_modifiers: Vec<String>,
    /// `anomaly`: the category of the anomaly the planet holds.
    pub anomaly: Option<String>,
    /// The planet's `flags`.
    pub flags: Vec<Flag>,
    /// `entity`: which of its class's models the planet has, from 0.
    pub entity: Option<u32>,
    /// `entity_name`: the model the planet is drawn as, in place of its class's.
    pub entity_name: Option<String>,
    /// Its owner's `graphical_culture`.
    pub culture: Option<String>,
    /// `shipclass_orbital_station`: the mining or research station's fleet.
    pub station: Option<u32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RawStarbase {
    pub id: u32,
    pub level: String,
    /// The entry's `type` key; empty when it names none.
    pub kind: String,
    /// The `station` ship's name: `$PLANET$ Station`, not the fleet's `Starbase`.
    pub name: NameTemplate,
    pub name_key: String,
    /// Through `station` → ship → fleet → `country.fleets_manager.owned_fleets`, falling
    /// back to the system's owner.
    pub owner: Option<u32>,
    /// Module and building keys in save order.
    pub modules: Vec<String>,
    pub buildings: Vec<String>,
    /// The `station` ship's hull, which the starbase shows as its own; both are zero
    /// when the entry names no station.
    pub hull: f64,
    pub max_hull: f64,
    /// Where the station stands, relative to the system's centre: the station fleet's
    /// `movement_manager.coordinate`, reached as `station` → ship → `fleet`. `None` when
    /// that fleet is gone or stands in another system.
    pub at: Option<(f64, f64)>,
    /// The planet the station fleet orbits: its `movement_manager.orbit.orbitable.planet`.
    /// An orbital ring's is the planet it rings.
    pub planet: Option<u32>,
    /// The `station` ship's `graphical_culture`.
    pub culture: Option<String>,
}

#[derive(Debug, Clone)]
pub(super) struct Countries {
    /// Country id → the colony its `capital` names.
    capitals: HashMap<u32, u32>,
    /// Countries whose `type` is `primitive`.
    primitives: HashSet<u32>,
    /// Country id → its `graphical_culture`.
    cultures: HashMap<u32, String>,
}

pub(super) fn countries(raw: &[RawCountry]) -> Countries {
    Countries {
        capitals: raw
            .iter()
            .filter_map(|c| Some((c.id, c.capital?)))
            .collect(),
        primitives: raw
            .iter()
            .filter(|c| c.country_type == "primitive")
            .map(|c| c.id)
            .collect(),
        cultures: raw
            .iter()
            .filter_map(|c| Some((c.id, c.graphical_culture.clone()?)))
            .collect(),
    }
}

impl Countries {
    /// Read again the capital of each of `ids`. Returns the colonies that became one or are one
    /// no longer.
    pub(super) fn refresh_capitals(
        &mut self,
        doc: &Document,
        ids: impl IntoIterator<Item = u32>,
        skipped: &mut Skipped,
    ) -> HashSet<u32> {
        let mut moved = HashSet::new();
        for id in ids {
            let country = row(doc, Table::Country, id);
            let country = skipped.keep(country).flatten();
            let now = country.and_then(|c| read::scalar_u32(&c.node, keys::CAPITAL, c.src));
            let was = match now {
                Some(colony) => self.capitals.insert(id, colony),
                None => self.capitals.remove(&id),
            };
            if was != now {
                moved.extend(was.into_iter().chain(now));
            }
        }
        moved
    }
}

/// The `type` key of deposit `id`, from the row an op added or else the top-level `deposit`
/// table as loaded.
fn deposit_kind(doc: &Document, id: u32) -> Result<Option<String>, ProjectionError> {
    let found = loaded_or_added(doc, EntityKind::Deposit, keys::DEPOSIT, id)?;
    Ok(found.and_then(|(node, src)| Some(read::scalar(&node, keys::TYPE, src)?.to_owned())))
}

/// Colony `id`'s `num_sapient_pops`. 4.x keeps pops in `colony`, not on the planet.
fn colony_pops(doc: &Document, id: u32) -> Result<Option<u32>, ProjectionError> {
    let found = loaded(doc, keys::COLONY, id)?;
    Ok(found.and_then(|(node, src)| read::scalar_u32(&node, keys::NUM_SAPIENT_POPS, src)))
}

/// Entity `id` of `section` as the file was opened with it; `None` for a tombstone.
pub(super) fn loaded<'d>(
    doc: &'d Document,
    section: &'static str,
    id: u32,
) -> Result<Option<(Node, &'d [u8])>, ProjectionError> {
    let src = doc.original();
    let Some(entity) = doc.index().entity(section, u64::from(id)) else {
        return Ok(None);
    };
    Ok(read::entity_node(entity, src, section)?.map(|node| (node, src)))
}

/// Entity `id` of `kind` as an op added it, or else as [`loaded`] from `section`.
pub(super) fn loaded_or_added<'d>(
    doc: &'d Document,
    kind: EntityKind,
    section: &'static str,
    id: u32,
) -> Result<Option<(Node, &'d [u8])>, ProjectionError> {
    match doc.added().get(kind, id) {
        Some(anchor) => current_entity(doc, section, u64::from(id), anchor),
        None => loaded(doc, section, id),
    }
}

/// Each of `statements`, entities of `planets.planet` in file order, as it now stands, filed
/// under its `coordinate.origin`; returns planet id → system id. `listed` is the system that
/// lists each planet.
pub(super) fn planets(
    doc: &Document,
    statements: Vec<(u32, Anchor)>,
    listed: &HashMap<u32, u32>,
    countries: &Countries,
    stars: &StarClasses,
    by_system: &mut HashMap<u32, RawSystemDetails>,
    skipped: &mut Skipped,
) -> HashMap<u32, u32> {
    let capitals: HashSet<u32> = countries.capitals.values().copied().collect();
    let mut planet_system = HashMap::new();
    for (id, anchor) in statements {
        let read = current_entity(doc, keys::PLANETS, u64::from(id), anchor);
        let system = listed.get(&id).map(std::slice::from_ref);
        let Some((node, src)) = skipped.keep_in(system.unwrap_or_default(), read).flatten() else {
            continue;
        };
        let planet = facts::planet::read(doc, &node, src);
        let Some((origin, details)) = planet
            .origin
            .and_then(|o| Some((o, by_system.get_mut(&o)?)))
        else {
            continue;
        };
        planet_system.insert(id, origin);
        let primary = details.primary == Some(id);
        let mut raw = raw_planet(id, &planet, &node, src, planet.role(primary, stars));
        raw.capital = planet.colony.is_some_and(|c| capitals.contains(&c));
        raw.pre_ftl = planet
            .owner
            .is_some_and(|o| countries.primitives.contains(&o));
        raw.culture = planet
            .owner
            .and_then(|o| countries.cultures.get(&o).cloned());
        for &deposit in &planet.deposits {
            let kind = skipped.keep_in(&[origin], deposit_kind(doc, deposit));
            let Some(kind) = kind.flatten() else {
                continue;
            };
            match raw.deposits.iter_mut().find(|(k, _)| *k == kind) {
                Some((_, count)) => *count += 1,
                None => raw.deposits.push((kind, 1)),
            }
        }
        if let Some(colony) = planet.colony {
            let pops = skipped.keep_in(&[origin], colony_pops(doc, colony));
            raw.pops = pops.flatten().unwrap_or(0);
        }
        details.planets.push(raw);
    }
    planet_system
}

/// The modifier names of `node`'s permanent `timed_modifier.items` (negative `days`).
fn permanent_modifiers(node: &Node, src: &[u8]) -> Vec<String> {
    read::timed_items(node, src)
        .filter(|item| read::permanent(item, src))
        .filter_map(|item| read::scalar(item, keys::MODIFIER, src))
        .map(|modifier| modifier.trim_matches('"').to_owned())
        .collect()
}

/// Planet `id` as its entity `node` reads, `planet` being its facts and `role` what it is
/// in its system. What other tables say of it, its capital, pre-FTL owner, deposits and
/// pops, is left empty.
fn raw_planet(id: u32, planet: &PlanetFacts, node: &Node, src: &[u8], role: BodyRole) -> RawPlanet {
    RawPlanet {
        id,
        class: planet.class.clone(),
        name: planet.name.clone(),
        name_key: planet.name_key.clone(),
        colonised: planet.colonised(),
        colony: planet.colony,
        capital: false,
        owner: planet.owner,
        moon: role == BodyRole::Moon,
        role,
        pre_ftl: false,
        size: planet.size,
        orbit: read::scalar_f64(node, keys::ORBIT, src),
        parent: planet.moon_of,
        at: read::coordinate(node, src).ok(),
        ring: planet.binary_flags & RING_FLAG != 0,
        deposits: Vec::new(),
        pops: 0,
        permanent_modifiers: permanent_modifiers(node, src),
        anomaly: planet.anomaly.clone(),
        flags: read::entity_flags(node, src),
        entity: read::scalar_u32(node, keys::ENTITY, src),
        entity_name: planet.entity_name.clone(),
        culture: None,
        station: planet.station,
    }
}

/// Planet `id` as its entity now reads, `primary` saying whether its system lists it first
/// and `stars` which bodies are stars, with what other tables say of it left empty; `None`
/// when the save holds no such planet.
pub(super) fn planet(
    doc: &Document,
    id: u32,
    primary: bool,
    stars: &StarClasses,
) -> Result<Option<RawPlanet>, ProjectionError> {
    let Some(anchor) = planet_statement(doc, id)? else {
        return Ok(None);
    };
    Ok(
        current_entity(doc, keys::PLANETS, u64::from(id), anchor)?.map(|(node, src)| {
            let facts = facts::planet::read(doc, &node, src);
            raw_planet(id, &facts, &node, src, facts.role(primary, stars))
        }),
    )
}

/// A planet and its moons read without their system's tables.
pub(super) struct PlanetAlone {
    /// The system its `coordinate.origin` names.
    pub origin: Option<u32>,
    /// The planet, then the moons its entity lists.
    pub planets: Vec<RawPlanet>,
}

/// Planet `id` and the moons its entity lists, as their entities now read, with what other
/// tables say of them left empty; `None` when the save holds no such planet. A moon that can't be
/// read is left out.
pub(super) fn planet_alone(
    doc: &Document,
    id: u32,
    stars: &StarClasses,
) -> Result<Option<PlanetAlone>, ProjectionError> {
    let Some(anchor) = planet_statement(doc, id)? else {
        return Ok(None);
    };
    let Some((node, src)) = current_entity(doc, keys::PLANETS, u64::from(id), anchor)? else {
        return Ok(None);
    };
    let facts = facts::planet::read(doc, &node, src);
    let primary = match facts.origin {
        Some(system) => primary_of(doc, system).ok().flatten(),
        None => None,
    };
    let role = facts.role(primary == Some(id), stars);
    let mut planets = vec![raw_planet(id, &facts, &node, src, role)];
    for moon in read::ids(&node, keys::MOONS, src) {
        let moon = planet(doc, moon, primary == Some(moon), stars);
        planets.extend(moon.ok().flatten());
    }
    Ok(Some(PlanetAlone {
        origin: facts.origin,
        planets,
    }))
}

/// Every live row of the top-level `megastructures`, the ones an op added included, filed
/// under its `coordinate.origin`, with its owner as [`GalaxyGraph::megastructure_owner`] says.
pub(super) fn megastructures(
    doc: &Document,
    graph: &GalaxyGraph,
    countries: &Countries,
    by_system: &mut HashMap<u32, RawSystemDetails>,
    skipped: &mut Skipped,
) {
    each_row(
        doc,
        EntityKind::Megastructure.into(),
        skipped,
        |row, skipped| {
            let mega = facts::megastructure::read(&row.node, row.src);
            let Some(origin) = mega.origin else {
                return;
            };
            let Some(details) = by_system.get_mut(&origin) else {
                return;
            };
            let owner = graph.megastructure_owner(Some(origin), mega.owner);
            let culture = mega
                .graphical_culture
                .or_else(|| owner.and_then(|owner| countries.cultures.get(&owner).cloned()));
            details.megastructures.push(MegastructureSummary {
                id: row.id,
                kind: mega.kind,
                owner,
                planet: mega.planet,
                at: mega.at,
                culture,
                made_body: match mega.planet {
                    Some(planet) => {
                        let made = made_by_megastructure(doc, planet);
                        skipped.keep_in(&[origin], made).unwrap_or(false)
                    }
                    None => false,
                },
                spawn: None,
            });
        },
    );
}

/// Whether a megastructure made planet `id`.
fn made_by_megastructure(doc: &Document, id: u32) -> Result<bool, ProjectionError> {
    let Some(anchor) = planet_statement(doc, id)? else {
        return Ok(false);
    };
    Ok(current_entity(doc, keys::PLANETS, u64::from(id), anchor)?
        .is_some_and(|(node, src)| facts::planet::made_by_structure(&node, src)))
}

/// Every site of `archaeological_sites.sites` the save now holds on a planet, the ones an op
/// added included, filed under the planet's system.
pub(super) fn sites(
    doc: &Document,
    planet_system: &HashMap<u32, u32>,
    by_system: &mut HashMap<u32, RawSystemDetails>,
    skipped: &mut Skipped,
) {
    for site in dig_sites::readable(doc, skipped) {
        let Some(planet) = site.planet else {
            continue;
        };
        let Some(details) = planet_system
            .get(&planet)
            .and_then(|s| by_system.get_mut(s))
        else {
            continue;
        };
        details.sites.push(ArchaeologySite {
            id: site.id,
            kind: site.kind,
            planet,
        });
    }
}

/// Each system's starbases, fleets, belts and `inner_radius`, in one pass over the bytes
/// now standing for its `galactic_object` entry: an added or rerolled system's facts are
/// only in the bytes the op wrote. Starbases and fleets are read through the
/// `starbase_mgr`, `ships` and `fleet` tables. Returns the system that lists each planet.
pub(super) fn present(
    doc: &Document,
    graph: &GalaxyGraph,
    by_system: &mut HashMap<u32, RawSystemDetails>,
    skipped: &mut Skipped,
) -> HashMap<u32, u32> {
    let mut listed = HashMap::new();
    let fleet_owner = graph.owners.fleet_owners();
    let mut ship_sizes = ShipSizes::new(doc);
    for (&id, details) in by_system.iter_mut() {
        let Some(anchor) = system_statement(doc, id) else {
            continue;
        };
        let read = current_entity(doc, keys::GALACTIC_OBJECT, u64::from(id), anchor);
        let Some((node, entity_src)) = skipped.keep(read).flatten() else {
            continue;
        };
        let planets = planet_ids(&node, entity_src);
        listed.extend(planets.into_iter().map(|planet| (planet, id)));
        let system = facts::system::read(&node, entity_src);
        read_geometry(doc, id, details, &node, entity_src, skipped);
        for starbase in system.starbases {
            let station = skipped.keep_in(&[id], read::station(doc, starbase));
            let Some(station) = station.flatten() else {
                continue;
            };
            let ship = station.ship.and_then(|ship| {
                let read = station_ship(doc, ship);
                skipped.keep_in(&[id], read).flatten()
            });
            let fleet = ship
                .as_ref()
                .and_then(|(s, src)| read::scalar_u32(s, keys::FLEET, src));
            let at = fleet.and_then(|fleet| standing(doc, fleet, id));
            let hull = ship
                .as_ref()
                .and_then(|(s, src)| facts::starbase::hull(s, src))
                .unwrap_or_default();
            details.starbases.push(RawStarbase {
                id: starbase,
                level: station.level,
                kind: station.kind,
                name: ship
                    .as_ref()
                    .map(|(s, src)| read::name(s, src))
                    .unwrap_or_default(),
                name_key: ship
                    .as_ref()
                    .map(|(s, src)| read::name_key(s, src))
                    .unwrap_or_default(),
                owner: graph.starbase_owner(id, starbase),
                modules: station.modules,
                buildings: station.buildings,
                hull: hull.hitpoints,
                max_hull: hull.max_hitpoints,
                at,
                planet: fleet.and_then(|fleet| fleets::orbited_planet(doc, fleet)),
                culture: ship
                    .as_ref()
                    .and_then(|(s, src)| read::scalar(s, keys::GRAPHICAL_CULTURE, src))
                    .map(str::to_owned),
            });
        }
        for fleet in system.fleet_presence {
            let owner = fleet_owner.get(&fleet).copied();
            let summary = fleet_summary(doc, id, fleet, owner, &mut ship_sizes, skipped);
            details.fleets.push(summary);
        }
    }
    listed
}

/// The first body system `id`'s entry now lists, which it is centred on.
fn primary_of(doc: &Document, id: u32) -> Result<Option<u32>, ProjectionError> {
    let Some(anchor) = system_statement(doc, id) else {
        return Ok(None);
    };
    Ok(
        current_entity(doc, keys::GALACTIC_OBJECT, u64::from(id), anchor)?
            .and_then(|(node, src)| planet_ids(&node, src).first().copied()),
    )
}

/// Read again system `id`'s belts and `inner_radius` from the bytes now standing for its
/// entry.
pub(super) fn refresh_geometry(
    doc: &Document,
    id: u32,
    details: &mut RawSystemDetails,
    skipped: &mut Skipped,
) {
    let Some(anchor) = system_statement(doc, id) else {
        return;
    };
    skipped.forget_entry(keys::GALACTIC_OBJECT, id);
    let read = current_entity(doc, keys::GALACTIC_OBJECT, u64::from(id), anchor);
    if let Some((node, src)) = skipped.keep(read).flatten() {
        read_geometry(doc, id, details, &node, src, skipped);
    }
    for wormhole in &mut details.wormholes {
        let Some(row) = skipped
            .keep(row(doc, Table::Wormhole, wormhole.id))
            .flatten()
        else {
            continue;
        };
        if let Ok((x, y)) = read::coordinate(&row.node, row.src) {
            wormhole.x = x;
            wormhole.y = y;
        }
    }
}

/// Where fleet `fleet` stands in system `system`: `None` when it is gone or stands elsewhere.
fn standing(doc: &Document, fleet: u32, system: u32) -> Option<(f64, f64)> {
    fleets::position(doc, fleet)
        .filter(|&(origin, _)| origin == system)
        .and_then(|(_, at)| at)
}

/// Read again where each of system `id`'s starbases stands, from the bytes now standing for
/// its station fleet.
pub(super) fn refresh_starbases(
    doc: &Document,
    id: u32,
    details: &mut RawSystemDetails,
    skipped: &mut Skipped,
) {
    for starbase in &mut details.starbases {
        let fleet = skipped.keep_in(&[id], station_fleet(doc, starbase.id));
        starbase.at = fleet.flatten().and_then(|fleet| standing(doc, fleet, id));
    }
}

/// Read again the point of each of the system's megastructures tied to a body of `bodies`,
/// from the bytes now standing for its row.
pub(super) fn refresh_megastructures(
    doc: &Document,
    bodies: &[u32],
    details: &mut RawSystemDetails,
    skipped: &mut Skipped,
) {
    let tied = details
        .megastructures
        .iter_mut()
        .filter(|m| m.planet.is_some_and(|p| bodies.contains(&p)));
    for mega in tied {
        let row = row(doc, Table::Megastructure, mega.id);
        if let Some(row) = skipped.keep(row).flatten() {
            mega.at = read::coordinate(&row.node, row.src).ok();
        }
    }
}

/// Every natural wormhole that can be read, filed under the system it stands in.
pub(super) fn wormholes(
    doc: &Document,
    graph: &GalaxyGraph,
    by_system: &mut HashMap<u32, RawSystemDetails>,
    skipped: &mut Skipped,
) {
    for wormhole in readable_wormholes(doc, &graph.systems, skipped) {
        if let Some(details) = by_system.get_mut(&wormhole.system) {
            details.wormholes.push(WormholeSummary {
                id: wormhole.id,
                bypass: wormhole.bypass,
                kind: wormhole.kind,
                partner: wormhole.partner,
                x: wormhole.at.0,
                y: wormhole.at.1,
            });
        }
    }
}

/// The belts, `inner_radius` and orbit lines that `node`, the entry of system `id`, lists.
fn read_geometry(
    doc: &Document,
    id: u32,
    details: &mut RawSystemDetails,
    node: &Node,
    src: &[u8],
    skipped: &mut Skipped,
) {
    details.inner_radius = read::scalar_f64(node, keys::INNER_RADIUS, src);
    details.belts.clear();
    for (belt, unread) in read_spec::each_belt(node, src) {
        details.belts.push(belt);
        if let Some(reason) = unread {
            let error = ProjectionError::EntityField {
                section: keys::GALACTIC_OBJECT,
                id: u64::from(id),
                reason: format!("{}: {reason}", keys::ASTEROID_BELTS),
            };
            skipped.list_in(&[id], error);
        }
    }
    details.primary = planet_ids(node, src).first().copied();
    details.orbit_lines = orbital_lines::listed(node, src)
        .into_iter()
        .filter_map(|line| {
            skipped
                .keep_in(&[id], orbital_lines::entry(doc, line))
                .flatten()
        })
        .map(|stood| stood.line)
        .collect();
}
