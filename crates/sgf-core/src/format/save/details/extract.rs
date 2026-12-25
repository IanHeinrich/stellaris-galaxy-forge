//! What the save's tables say about one system, extracted from the bytes.
//!
//! Save keys are kept as written (`d_energy_5`, `pc_continental`); turning them into what
//! the UI shows is [`super::resolve`]'s job.

use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};

use crate::cst::Node;
use crate::document::Document;
use crate::emit::system::RING_FLAG;
use crate::entity::facts;
use crate::entity::facts::planet::{BodyRole, PlanetFacts};
use crate::entity::views::EntityKind;
use crate::format::save::added::{Table, row, rows};
use crate::format::save::galaxy::bodies::planet_ids;
use crate::format::save::galaxy::bypasses::{NATURAL, natural_wormholes};
use crate::format::save::galaxy::fleets;
use crate::format::save::galaxy::starbases::{station, station_ship};
use crate::format::save::system_spec::BeltSpec;
use crate::format::save::{dig_sites, orbital_lines, read_spec};
use crate::format::save::{planet_statement, system_statement};
use crate::overlay::Anchor;
use crate::projections::galaxy::{GalaxyGraph, ProjectionError, StarClasses};
use crate::projections::name::NameTemplate;
use crate::projections::read::{self, RawCountry, current_entity};
use crate::views::Flag;
use crate::views::details::{
    ArchaeologySite, FleetSummary, MegastructureSummary, OrbitLine, ShipSizeCount, WormholeSummary,
};
use crate::{as_u32, keys};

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
    ) -> Result<HashSet<u32>, ProjectionError> {
        let mut moved = HashSet::new();
        for id in ids {
            let country = row(doc, Table::Entity(EntityKind::Country), id)?;
            let now = country.and_then(|c| read::scalar_u32(&c.node, keys::CAPITAL, c.src));
            let was = match now {
                Some(colony) => self.capitals.insert(id, colony),
                None => self.capitals.remove(&id),
            };
            if was != now {
                moved.extend(was.into_iter().chain(now));
            }
        }
        Ok(moved)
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
fn loaded<'d>(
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
fn loaded_or_added<'d>(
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

/// The `ship_size` of each ship asked for, through
/// `ships.<id>.ship_design_implementation` → `ship_design.<id>.growth_stages`.
struct ShipSizes<'d> {
    doc: &'d Document,
    /// The sizes of the growth stages of each design a ship asked for is built to.
    stages: HashMap<u32, Vec<String>>,
}

impl ShipSizes<'_> {
    fn of(&mut self, ship: u32) -> Result<Option<String>, ProjectionError> {
        let Some((node, src)) = loaded_or_added(self.doc, EntityKind::Ship, keys::SHIPS, ship)?
        else {
            return Ok(None);
        };
        let Some(implementation) = node.find(keys::SHIP_DESIGN_IMPLEMENTATION, src) else {
            return Ok(None);
        };
        let Some(design) = read::scalar_u32(implementation, keys::DESIGN, src) else {
            return Ok(None);
        };
        let stages = match self.stages.entry(design) {
            Entry::Occupied(known) => known.into_mut(),
            Entry::Vacant(unknown) => unknown.insert(growth_stages(self.doc, design)?),
        };
        let stage = read::scalar_u32(implementation, keys::GROWTH_STAGE, src).unwrap_or(0);
        let stage = usize::try_from(stage).unwrap_or(0);
        Ok(stages.get(stage).or_else(|| stages.first()).cloned())
    }
}

/// The `ship_size` of each growth stage of design `id`.
fn growth_stages(doc: &Document, id: u32) -> Result<Vec<String>, ProjectionError> {
    let Some((node, src)) = loaded(doc, keys::SHIP_DESIGN, id)? else {
        return Ok(Vec::new());
    };
    let Some(stages) = node.find(keys::GROWTH_STAGES, src) else {
        return Ok(Vec::new());
    };
    Ok(stages
        .children()
        .iter()
        .filter_map(|stage| Some(read::scalar(stage, keys::SHIP_SIZE, src)?.to_owned()))
        .collect())
}

/// Each of `statements`, entities of `planets.planet` in file order, as it now stands, filed
/// under its `coordinate.origin`; returns planet id → system id.
pub(super) fn planets(
    doc: &Document,
    statements: Vec<(u32, Anchor)>,
    countries: &Countries,
    stars: &StarClasses,
    by_system: &mut HashMap<u32, RawSystemDetails>,
) -> Result<HashMap<u32, u32>, ProjectionError> {
    let capitals: HashSet<u32> = countries.capitals.values().copied().collect();
    let mut planet_system = HashMap::new();
    for (id, anchor) in statements {
        let Some((node, src)) = current_entity(doc, keys::PLANETS, u64::from(id), anchor)? else {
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
            let Some(kind) = deposit_kind(doc, deposit)? else {
                continue;
            };
            match raw.deposits.iter_mut().find(|(k, _)| *k == kind) {
                Some((_, count)) => *count += 1,
                None => raw.deposits.push((kind, 1)),
            }
        }
        if let Some(colony) = planet.colony {
            raw.pops = colony_pops(doc, colony)?.unwrap_or(0);
        }
        details.planets.push(raw);
    }
    Ok(planet_system)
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
/// tables say of them left empty; `None` when the save holds no such planet.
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
        Some(system) => primary_of(doc, system)?,
        None => None,
    };
    let role = facts.role(primary == Some(id), stars);
    let mut planets = vec![raw_planet(id, &facts, &node, src, role)];
    for moon in read::ids(&node, keys::MOONS, src) {
        planets.extend(planet(doc, moon, primary == Some(moon), stars)?);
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
) -> Result<(), ProjectionError> {
    for row in rows(doc, Table::Entity(EntityKind::Megastructure))? {
        let mega = facts::megastructure::read(&row.node, row.src);
        let Some(origin) = mega.origin else {
            continue;
        };
        let Some(details) = by_system.get_mut(&origin) else {
            continue;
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
                Some(planet) => made_by_megastructure(doc, planet)?,
                None => false,
            },
            spawn: None,
        });
    }
    Ok(())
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
) -> Result<(), ProjectionError> {
    for (_, site) in dig_sites::sites(doc)? {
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
    Ok(())
}

/// A fleet system `system` lists but the `fleet` table lacks is still present, as an empty one.
fn fleet_summary(
    doc: &Document,
    system: u32,
    fleet: u32,
    owner: Option<u32>,
    ship_sizes: &mut ShipSizes<'_>,
) -> Result<FleetSummary, ProjectionError> {
    let mut summary = FleetSummary {
        id: fleet,
        name: NameTemplate::default(),
        name_key: String::new(),
        owner,
        military: false,
        military_power: 0.0,
        ships: 0,
        planet_killer: false,
        disabled_ships: 0,
        ship_sizes: Vec::new(),
        order: None,
        works: Vec::new(),
        at: None,
        heading: None,
        boss: false,
        station: false,
        orbits: None,
    };
    let Some(anchor) = fleets::record(doc, EntityKind::Fleet, fleet) else {
        return Ok(summary);
    };
    let Some((node, src)) = current_entity(doc, keys::FLEET, u64::from(fleet), anchor)? else {
        return Ok(summary);
    };
    place(&mut summary, fleets::movement(&node, src, system));
    let facts = facts::fleet::read(&node, src);
    summary.boss = facts.boss;
    summary.station = facts.station;
    summary.name = facts.name;
    summary.name_key = facts.name_key;
    summary.military = facts.military;
    summary.military_power = facts.military_power;
    summary.disabled_ships = facts.disabled_ships;
    summary.order = facts.order.map(|o| o.key);
    let ships = facts.ships;
    summary.ships = as_u32(ships.len());
    for &ship in &ships {
        let Some(key) = ship_sizes.of(ship)? else {
            continue;
        };
        match summary.ship_sizes.iter_mut().find(|s| s.key == key) {
            Some(size) => size.count += 1,
            None => summary.ship_sizes.push(ShipSizeCount { key, count: 1 }),
        }
    }
    if summary.military_power == 0.0 {
        summary.planet_killer = ships.iter().any(|&ship| carries_planet_killer(doc, ship));
    }
    Ok(summary)
}

fn place(summary: &mut FleetSummary, movement: fleets::Movement) {
    summary.at = movement.at;
    summary.heading = movement.heading;
    summary.orbits = movement.orbits;
}

/// Read again where each of system `id`'s fleets stands, from the bytes now standing for it.
pub(super) fn refresh_fleets(
    doc: &Document,
    id: u32,
    details: &mut RawSystemDetails,
) -> Result<(), ProjectionError> {
    for fleet in &mut details.fleets {
        let Some(anchor) = fleets::record(doc, EntityKind::Fleet, fleet.id) else {
            continue;
        };
        if let Some((node, src)) = current_entity(doc, keys::FLEET, u64::from(fleet.id), anchor)? {
            place(fleet, fleets::movement(&node, src, id));
        }
    }
    Ok(())
}

/// Whether the ship entity's text names a `PLANET_KILLER` component slot.
fn carries_planet_killer(doc: &Document, ship: u32) -> bool {
    fleets::record(doc, EntityKind::Ship, ship)
        .and_then(|anchor| doc.current(anchor).ok())
        .is_some_and(|text| memchr::memmem::find(text, b"PLANET_KILLER").is_some())
}

/// Each system's starbases, fleets, belts and `inner_radius`, in one pass over the bytes
/// now standing for its `galactic_object` entry: an added or rerolled system's facts are
/// only in the bytes the op wrote. Starbases and fleets are read through the
/// `starbase_mgr`, `ships` and `fleet` tables.
pub(super) fn present(
    doc: &Document,
    graph: &GalaxyGraph,
    by_system: &mut HashMap<u32, RawSystemDetails>,
) -> Result<(), ProjectionError> {
    let fleet_owner = graph.owners.fleet_owners();
    let mut ship_sizes = ShipSizes {
        doc,
        stages: HashMap::new(),
    };
    for (&id, details) in by_system.iter_mut() {
        let Some(anchor) = system_statement(doc, id) else {
            continue;
        };
        let Some((node, entity_src)) =
            current_entity(doc, keys::GALACTIC_OBJECT, u64::from(id), anchor)?
        else {
            continue;
        };
        let system = facts::system::read(&node, entity_src);
        read_geometry(doc, details, &node, entity_src)?;
        for starbase in system.starbases {
            let Some(station) = read::station(doc, starbase)? else {
                continue;
            };
            let ship = match station.ship {
                Some(ship) => station_ship(doc, ship)?,
                None => None,
            };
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
            details
                .fleets
                .push(fleet_summary(doc, id, fleet, owner, &mut ship_sizes)?);
        }
    }
    Ok(())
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
) -> Result<(), ProjectionError> {
    let Some(anchor) = system_statement(doc, id) else {
        return Ok(());
    };
    if let Some((node, src)) = current_entity(doc, keys::GALACTIC_OBJECT, u64::from(id), anchor)? {
        read_geometry(doc, details, &node, src)?;
    }
    for wormhole in &mut details.wormholes {
        let Some(row) = row(doc, NATURAL, wormhole.id)? else {
            continue;
        };
        if let Ok((x, y)) = read::coordinate(&row.node, row.src) {
            wormhole.x = x;
            wormhole.y = y;
        }
    }
    Ok(())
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
) -> Result<(), ProjectionError> {
    for starbase in &mut details.starbases {
        let station = station(doc, starbase.id)?;
        starbase.at = station
            .and_then(|station| station.fleet)
            .and_then(|fleet| standing(doc, fleet, id));
    }
    Ok(())
}

/// Read again the point of each of the system's megastructures tied to a body of `bodies`,
/// from the bytes now standing for its row.
pub(super) fn refresh_megastructures(
    doc: &Document,
    bodies: &[u32],
    details: &mut RawSystemDetails,
) -> Result<(), ProjectionError> {
    let tied = details
        .megastructures
        .iter_mut()
        .filter(|m| m.planet.is_some_and(|p| bodies.contains(&p)));
    for mega in tied {
        if let Some(row) = row(doc, Table::Entity(EntityKind::Megastructure), mega.id)? {
            mega.at = read::coordinate(&row.node, row.src).ok();
        }
    }
    Ok(())
}

/// Every natural wormhole the save holds, filed under the system it stands in.
pub(super) fn wormholes(
    doc: &Document,
    graph: &GalaxyGraph,
    by_system: &mut HashMap<u32, RawSystemDetails>,
) -> Result<(), ProjectionError> {
    for wormhole in natural_wormholes(doc, &graph.systems)? {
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
    Ok(())
}

/// The belts, `inner_radius` and orbit lines the system's entry `node` lists. A belt list
/// with a radius that cannot be read leaves the system without belts.
fn read_geometry(
    doc: &Document,
    details: &mut RawSystemDetails,
    node: &Node,
    src: &[u8],
) -> Result<(), ProjectionError> {
    details.inner_radius = read::scalar_f64(node, keys::INNER_RADIUS, src);
    details.belts = read_spec::belts_in(node, src).unwrap_or_default();
    details.primary = planet_ids(node, src).first().copied();
    details.orbit_lines = orbital_lines::of_system(doc, node, src)?
        .into_iter()
        .map(|stood| stood.line)
        .collect();
    Ok(())
}
