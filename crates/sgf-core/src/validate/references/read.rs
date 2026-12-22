//! What the reference rules read from a save: the keys they need from each table, read
//! entity by entity through the index. Each entity's statements are indexed and only the
//! keys a rule names are parsed, because a country or a ship runs to kilobytes of which the
//! rules read one or two keys.

use std::collections::{HashMap, HashSet};

use crate::cst::Node;
use crate::document::scan_inner;
use crate::emit::megastructure::MEGASTRUCTURE_OWNER;
use crate::emit::system::{NATURAL_WORMHOLE_OWNER, PLANET_HOLDER};
use crate::entity::address;
use crate::entity::views::EntityKind;
use crate::format::save::galaxy::fleets::IDLE;
use crate::projections::galaxy::ProjectionError;
use crate::projections::read;
use crate::scan::{self, Entity, Index, Value};
use crate::{NULL_ID, keys};

/// `carrier.type` of a colony on a planet.
const PLANET_CARRIER: &str = "planet";

/// A table a finding names an entry of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Entity(EntityKind),
    Bypass,
    AmbientObject,
    OrbitalLine,
    Leader,
    Army,
    /// A top-level `nebula` section, by its place among them.
    Nebula,
    /// A `clusters` entry, by its place in the block.
    Cluster,
}

impl Kind {
    pub(super) const SYSTEM: Self = Self::Entity(EntityKind::System);
    pub(super) const PLANET: Self = Self::Entity(EntityKind::Planet);
    pub(super) const DEPOSIT: Self = Self::Entity(EntityKind::Deposit);
    pub(super) const FLEET: Self = Self::Entity(EntityKind::Fleet);
    pub(super) const SHIP: Self = Self::Entity(EntityKind::Ship);
    pub(super) const STARBASE: Self = Self::Entity(EntityKind::Starbase);
    pub(super) const COLONY: Self = Self::Entity(EntityKind::Colony);
    pub(super) const MEGASTRUCTURE: Self = Self::Entity(EntityKind::Megastructure);
    pub(super) const WORMHOLE: Self = Self::Entity(EntityKind::Wormhole);
    pub(super) const SECTOR: Self = Self::Entity(EntityKind::Sector);
    pub(super) const COUNTRY: Self = Self::Entity(EntityKind::Country);

    /// The table's path in the save: `planets.planet`, `fleet`.
    pub(super) fn path(self) -> String {
        match self {
            Self::Entity(kind) => {
                let table = address(kind);
                match table.inner {
                    Some(inner) => format!("{}.{inner}", table.section),
                    None => table.section.to_owned(),
                }
            }
            Self::Bypass => keys::BYPASSES.to_owned(),
            Self::AmbientObject => keys::AMBIENT_OBJECT.to_owned(),
            Self::OrbitalLine => keys::ORBITAL_LINE.to_owned(),
            Self::Leader => keys::LEADERS.to_owned(),
            Self::Army => keys::ARMY.to_owned(),
            Self::Nebula => keys::NEBULA.to_owned(),
            Self::Cluster => keys::CLUSTERS.to_owned(),
        }
    }
}

/// One entry of a table, as a finding names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Ref {
    pub kind: Kind,
    pub id: u32,
}

impl Ref {
    pub(super) const fn new(kind: Kind, id: u32) -> Self {
        Self { kind, id }
    }

    /// `planets.planet 9010`: the table's path and the entry's id, as the file writes them.
    pub(super) fn text(self) -> String {
        format!("{} {}", self.kind.path(), self.id)
    }
}

/// The entries of one table: each id in file order with whether it is live rather than a
/// tombstone, and what the rules read from the live ones.
pub(super) struct Table<T> {
    pub entries: Vec<(u32, bool)>,
    /// The first live entry of each id.
    pub live: HashMap<u32, T>,
}

impl<T> Table<T> {
    fn empty() -> Self {
        Self {
            entries: Vec::new(),
            live: HashMap::new(),
        }
    }

    pub(super) fn has(&self, id: u32) -> bool {
        self.live.contains_key(&id)
    }

    pub(super) fn get(&self, id: u32) -> Option<&T> {
        self.live.get(&id)
    }

    /// The live entries in file order, an id held twice given once.
    pub(super) fn iter(&self) -> impl Iterator<Item = (u32, &T)> {
        let mut seen = HashSet::new();
        self.entries
            .iter()
            .filter(move |&&(id, live)| live && seen.insert(id))
            .filter_map(|&(id, _)| Some((id, self.live.get(&id)?)))
    }
}

pub(super) struct System {
    /// Each `planet=` line.
    pub planets: Vec<u32>,
    pub starbases: Vec<u32>,
    pub fleet_presence: Vec<u32>,
    pub colonies: Vec<u32>,
    pub bypasses: Vec<u32>,
    pub natural_wormholes: Vec<u32>,
    pub megastructures: Vec<u32>,
    pub ambient_objects: Vec<u32>,
    pub orbital_lines: Vec<u32>,
    pub sector: Option<u32>,
}

pub(super) struct Planet {
    /// `coordinate.origin`.
    pub origin: Option<u32>,
    pub moon_of: Option<u32>,
    pub moons: Vec<u32>,
    pub deposits: Vec<u32>,
    pub colony: Option<u32>,
    /// `shipclass_orbital_station`: the fleet of its mining or research station.
    pub station: Option<u32>,
    pub owner: Option<u32>,
    pub controller: Option<u32>,
}

/// What holds a deposit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Holder {
    Planet(u32),
    /// A holder of another type.
    Other,
    None,
}

pub(super) struct Deposit {
    /// `killed=yes`: 4.6 keeps such a deposit without a holder.
    pub killed: bool,
    pub holder: Holder,
    /// The key the holder is written under: `deposit_holder` from 4.0, `planet` before.
    pub holder_key: &'static str,
}

pub(super) struct Fleet {
    pub ships: Vec<u32>,
    /// `movement_manager.coordinate.origin`.
    pub origin: Option<u32>,
    /// `movement_manager.state` is `move_idle`.
    pub idle: bool,
}

pub(super) struct Ship {
    pub fleet: Option<u32>,
}

pub(super) struct Starbase {
    /// `station`: its station ship.
    pub station: Option<u32>,
}

pub(super) struct Colony {
    /// `carrier.reference` when `carrier.type` is a planet.
    pub planet: Option<u32>,
}

pub(super) struct Megastructure {
    pub origin: Option<u32>,
    pub bypass: Option<u32>,
}

/// What owns a bypass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Owner {
    Megastructure(u32),
    Wormhole(u32),
    Other,
}

pub(super) struct Bypass {
    pub owner: Owner,
    pub linked_to: Option<u32>,
}

/// A row that stands in a system and names its bypass: a natural wormhole.
pub(super) struct Wormhole {
    pub origin: Option<u32>,
    pub bypass: Option<u32>,
}

pub(super) struct Placed {
    pub origin: Option<u32>,
}

pub(super) struct Sector {
    pub systems: Vec<u32>,
}

pub(super) struct Country {
    /// Colony ids where the save has a `colony` table, planet ids before.
    pub owned_planets: Vec<u32>,
    /// `fleets_manager.owned_fleets`.
    pub owned_fleets: Vec<u32>,
    pub owned_megastructures: Vec<u32>,
}

/// Everything the rules read from one save.
pub(super) struct Save {
    pub systems: Table<System>,
    pub planets: Table<Planet>,
    pub deposits: Table<Deposit>,
    pub fleets: Table<Fleet>,
    pub ships: Table<Ship>,
    pub starbases: Table<Starbase>,
    /// `None` before 4.0, whose saves have no `colony` table and name planets where later
    /// ones name colonies.
    pub colonies: Option<Table<Colony>>,
    pub megastructures: Table<Megastructure>,
    pub bypasses: Table<Bypass>,
    pub wormholes: Table<Wormhole>,
    pub ambient_objects: Table<Placed>,
    /// `None` where the save has no `orbital_line` table (3.x).
    pub orbital_lines: Option<Table<()>>,
    pub sectors: Table<Sector>,
    pub countries: Table<Country>,
    pub leaders: Table<()>,
    pub armies: Table<()>,
    /// `last_created_system`.
    pub system_counter: Option<u32>,
    /// The `galactic_object=` lines of each `nebula` section, in file order.
    pub nebulae: Vec<Vec<u32>>,
    /// The `objects` of each `clusters` entry, in file order.
    pub clusters: Vec<Vec<u32>>,
}

impl Save {
    pub(super) fn read(src: &[u8], index: &Index) -> Result<Self, ProjectionError> {
        let planets_index = scan_inner(index, src, keys::PLANETS)?;
        let starbases_index = scan_inner(index, src, keys::STARBASE_MGR)?;
        let inner = |found: &Option<Index>, key: &str| -> Vec<Entity> {
            found
                .as_ref()
                .map(|i| i.entities(key).to_vec())
                .unwrap_or_default()
        };
        let top = |key: &str| index.entities(key);
        Ok(Self {
            systems: table(
                src,
                top(keys::GALACTIC_OBJECT),
                keys::GALACTIC_OBJECT,
                system,
            )?,
            planets: table(
                src,
                &inner(&planets_index, keys::PLANET),
                keys::PLANETS,
                planet,
            )?,
            deposits: table(src, top(keys::DEPOSIT), keys::DEPOSIT, deposit)?,
            fleets: table(src, top(keys::FLEET), keys::FLEET, fleet)?,
            ships: table(src, top(keys::SHIPS), keys::SHIPS, |f| {
                Ok(Ship {
                    fleet: f.id(keys::FLEET),
                })
            })?,
            starbases: table(
                src,
                &inner(&starbases_index, keys::STARBASES),
                keys::STARBASE_MGR,
                |f| {
                    Ok(Starbase {
                        station: f.id(keys::STATION),
                    })
                },
            )?,
            colonies: match index.section(keys::COLONY) {
                Some(_) => Some(table(src, top(keys::COLONY), keys::COLONY, colony)?),
                None => None,
            },
            megastructures: table(src, top(keys::MEGASTRUCTURES), keys::MEGASTRUCTURES, |f| {
                Ok(Megastructure {
                    origin: f.origin()?,
                    bypass: f.id(keys::BYPASS),
                })
            })?,
            bypasses: table(src, top(keys::BYPASSES), keys::BYPASSES, bypass)?,
            wormholes: table(
                src,
                top(keys::NATURAL_WORMHOLES),
                keys::NATURAL_WORMHOLES,
                |f| {
                    Ok(Wormhole {
                        origin: f.origin()?,
                        bypass: f.id(keys::BYPASS),
                    })
                },
            )?,
            ambient_objects: table(src, top(keys::AMBIENT_OBJECT), keys::AMBIENT_OBJECT, |f| {
                Ok(Placed {
                    origin: f.origin()?,
                })
            })?,
            orbital_lines: index
                .section(keys::ORBITAL_LINE)
                .map(|_| ids_only(top(keys::ORBITAL_LINE))),
            sectors: table(src, top(keys::SECTORS), keys::SECTORS, |f| {
                Ok(Sector {
                    systems: f.ids(keys::SYSTEMS)?,
                })
            })?,
            countries: table(src, top(keys::COUNTRY), keys::COUNTRY, country)?,
            leaders: ids_only(top(keys::LEADERS)),
            armies: ids_only(top(keys::ARMY)),
            system_counter: index
                .section(keys::LAST_CREATED_SYSTEM)
                .and_then(|section| match section.value {
                    Value::Scalar(span) => id_text(span.slice(src)),
                    Value::Block { .. } => None,
                }),
            nebulae: nebulae(src, index)?,
            clusters: clusters(src, index)?,
        })
    }

    /// Every table whose ids the rules hold unique, with its entries.
    pub(super) fn id_tables(&self) -> Vec<(Kind, &[(u32, bool)])> {
        let mut tables: Vec<(Kind, &[(u32, bool)])> = vec![
            (Kind::SYSTEM, &self.systems.entries),
            (Kind::PLANET, &self.planets.entries),
            (Kind::DEPOSIT, &self.deposits.entries),
            (Kind::MEGASTRUCTURE, &self.megastructures.entries),
            (Kind::WORMHOLE, &self.wormholes.entries),
            (Kind::AmbientObject, &self.ambient_objects.entries),
            (Kind::FLEET, &self.fleets.entries),
            (Kind::SHIP, &self.ships.entries),
            (Kind::STARBASE, &self.starbases.entries),
            (Kind::Leader, &self.leaders.entries),
            (Kind::Army, &self.armies.entries),
            (Kind::COUNTRY, &self.countries.entries),
        ];
        if let Some(colonies) = &self.colonies {
            tables.push((Kind::COLONY, &colonies.entries));
        }
        tables
    }

    /// The live system `of` stands in, found through what it names: a planet or a fleet
    /// through its own origin, a ship through its fleet, a deposit or a colony through its
    /// planet, a starbase or a bypass through the system that lists it.
    pub(super) fn system_of(&self, of: Ref) -> Option<u32> {
        let id = of.id;
        let system = match of.kind {
            Kind::SYSTEM => Some(id),
            Kind::PLANET => self.planets.get(id)?.origin,
            Kind::FLEET => self.fleets.get(id)?.origin,
            Kind::SHIP => {
                let fleet = self.ships.get(id)?.fleet?;
                self.fleets.get(fleet)?.origin
            }
            Kind::DEPOSIT => match self.deposits.get(id)?.holder {
                Holder::Planet(planet) => self.planets.get(planet)?.origin,
                Holder::Other | Holder::None => None,
            },
            Kind::COLONY => {
                let planet = self.colonies.as_ref()?.get(id)?.planet?;
                self.planets.get(planet)?.origin
            }
            Kind::MEGASTRUCTURE => self.megastructures.get(id)?.origin,
            Kind::WORMHOLE => self.wormholes.get(id)?.origin,
            Kind::AmbientObject => self.ambient_objects.get(id)?.origin,
            Kind::STARBASE => self.lister(|s| &s.starbases, id),
            Kind::Bypass => self.lister(|s| &s.bypasses, id),
            _ => None,
        };
        system.filter(|&s| self.systems.has(s))
    }

    /// The lowest live system whose list `list` names `id`.
    fn lister(&self, list: impl Fn(&System) -> &Vec<u32>, id: u32) -> Option<u32> {
        self.systems
            .live
            .iter()
            .filter(|(_, system)| list(system).contains(&id))
            .map(|(&s, _)| s)
            .min()
    }
}

/// One entity's top-level statements, indexed so that each key a rule reads is parsed on
/// its own.
pub(super) struct Fields<'a> {
    src: &'a [u8],
    index: Index,
    section: &'static str,
    id: u64,
}

impl<'a> Fields<'a> {
    /// `None` for a tombstone.
    fn of(
        src: &'a [u8],
        entity: &Entity,
        section: &'static str,
    ) -> Result<Option<Self>, ProjectionError> {
        let Value::Block { open, close } = entity.value else {
            return Ok(None);
        };
        let index =
            scan::scan_range(src, open + 1..close).map_err(|e| ProjectionError::EntityField {
                section,
                id: entity.id,
                reason: e.to_string(),
            })?;
        Ok(Some(Self {
            src,
            index,
            section,
            id: entity.id,
        }))
    }

    /// The id the scalar `key=` holds; `None` when it is missing, not an id or null.
    fn id(&self, key: &str) -> Option<u32> {
        match self.index.section(key)?.value {
            Value::Scalar(span) => id_text(span.slice(self.src)),
            Value::Block { .. } => None,
        }
    }

    fn has(&self, key: &str) -> bool {
        self.index.section(key).is_some()
    }

    /// The ids every `key=` statement names: its value, or the items of its block. Null
    /// ids are left out.
    fn ids(&self, key: &str) -> Result<Vec<u32>, ProjectionError> {
        let mut ids = Vec::new();
        for section in self.index.sections_named(key) {
            match section.value {
                Value::Scalar(span) => ids.extend(id_text(span.slice(self.src))),
                Value::Block { .. } => {
                    let root = self.parse(section.stmt)?;
                    ids.extend(
                        read::ids(&root, key, self.src)
                            .into_iter()
                            .filter(|&id| id != NULL_ID),
                    );
                }
            }
        }
        Ok(ids)
    }

    /// The statement `key=`, parsed: the root whose one child it is. `None` when missing.
    fn statement(&self, key: &str) -> Result<Option<Node>, ProjectionError> {
        self.index
            .section(key)
            .map(|section| self.parse(section.stmt))
            .transpose()
    }

    /// `coordinate.origin`, when it names a system.
    fn origin(&self) -> Result<Option<u32>, ProjectionError> {
        Ok(self
            .statement(keys::COORDINATE)?
            .and_then(|root| read::origin(&root, self.src))
            .filter(|&id| id != NULL_ID))
    }

    fn parse(&self, stmt: crate::Span) -> Result<Node, ProjectionError> {
        crate::cst::parse(stmt.slice(self.src), stmt.start).map_err(|source| {
            ProjectionError::Entity {
                section: self.section,
                id: self.id,
                source,
            }
        })
    }
}

/// An id as the save writes it; `None` for the null id or anything else.
fn id_text(bytes: &[u8]) -> Option<u32> {
    std::str::from_utf8(scan::unquote(bytes))
        .ok()?
        .parse()
        .ok()
        .filter(|&id| id != NULL_ID)
}

fn table<T>(
    src: &[u8],
    entities: &[Entity],
    section: &'static str,
    read: impl Fn(&Fields) -> Result<T, ProjectionError>,
) -> Result<Table<T>, ProjectionError> {
    let mut table = Table::empty();
    for entity in entities {
        let Ok(id) = u32::try_from(entity.id) else {
            continue;
        };
        let fields = Fields::of(src, entity, section)?;
        table.entries.push((id, fields.is_some()));
        if let Some(fields) = fields
            && !table.live.contains_key(&id)
        {
            table.live.insert(id, read(&fields)?);
        }
    }
    Ok(table)
}

/// A table whose entries the rules only count by id.
fn ids_only(entities: &[Entity]) -> Table<()> {
    let mut table = Table::empty();
    for entity in entities {
        let Ok(id) = u32::try_from(entity.id) else {
            continue;
        };
        let live = matches!(entity.value, Value::Block { .. });
        table.entries.push((id, live));
        if live {
            table.live.insert(id, ());
        }
    }
    table
}

fn system(f: &Fields) -> Result<System, ProjectionError> {
    Ok(System {
        planets: f.ids(keys::PLANET)?,
        starbases: f.ids(keys::STARBASES)?,
        fleet_presence: f.ids(keys::FLEET_PRESENCE)?,
        colonies: f.ids(keys::COLONIES)?,
        bypasses: f.ids(keys::BYPASSES)?,
        natural_wormholes: f.ids(keys::NATURAL_WORMHOLES)?,
        megastructures: f.ids(keys::MEGASTRUCTURES)?,
        ambient_objects: f.ids(keys::AMBIENT_OBJECT)?,
        orbital_lines: f.ids(keys::ORBITAL_LINE)?,
        sector: f.id(keys::SECTOR),
    })
}

fn planet(f: &Fields) -> Result<Planet, ProjectionError> {
    Ok(Planet {
        origin: f.origin()?,
        moon_of: f.id(keys::MOON_OF),
        moons: f.ids(keys::MOONS)?,
        deposits: f.ids(keys::DEPOSITS)?,
        colony: f.id(keys::COLONY),
        station: f.id(keys::SHIPCLASS_ORBITAL_STATION),
        owner: f.id(keys::OWNER),
        controller: f.id(keys::CONTROLLER),
    })
}

fn deposit(f: &Fields) -> Result<Deposit, ProjectionError> {
    let (holder, holder_key) = match f.statement(keys::DEPOSIT_HOLDER)? {
        Some(root) => {
            let held = root.find(keys::DEPOSIT_HOLDER, f.src);
            let kind = held.and_then(|h| read::scalar(h, keys::TYPE, f.src));
            let id = held
                .and_then(|h| read::scalar_u32(h, keys::ID, f.src))
                .filter(|&id| id != NULL_ID);
            let holder = match (kind, id) {
                (Some(PLANET_HOLDER), Some(planet)) => Holder::Planet(planet),
                (_, Some(_)) => Holder::Other,
                (_, None) => Holder::None,
            };
            (holder, keys::DEPOSIT_HOLDER)
        }
        None => match f.id(keys::PLANET) {
            Some(planet) => (Holder::Planet(planet), keys::PLANET),
            None => (Holder::None, keys::DEPOSIT_HOLDER),
        },
    };
    Ok(Deposit {
        killed: f.has(keys::KILLED),
        holder,
        holder_key,
    })
}

fn fleet(f: &Fields) -> Result<Fleet, ProjectionError> {
    let movement = f.statement(keys::MOVEMENT_MANAGER)?;
    let manager = movement
        .as_ref()
        .and_then(|root| root.find(keys::MOVEMENT_MANAGER, f.src));
    Ok(Fleet {
        ships: f.ids(keys::SHIPS)?,
        origin: manager
            .and_then(|m| read::origin(m, f.src))
            .filter(|&id| id != NULL_ID),
        idle: manager.and_then(|m| read::scalar(m, keys::STATE, f.src)) == Some(IDLE),
    })
}

fn colony(f: &Fields) -> Result<Colony, ProjectionError> {
    let root = f.statement(keys::CARRIER)?;
    let carrier = root.as_ref().and_then(|r| r.find(keys::CARRIER, f.src));
    Ok(Colony {
        planet: carrier
            .filter(|c| read::scalar(c, keys::TYPE, f.src) == Some(PLANET_CARRIER))
            .and_then(|c| read::scalar_u32(c, keys::REFERENCE, f.src))
            .filter(|&id| id != NULL_ID),
    })
}

fn bypass(f: &Fields) -> Result<Bypass, ProjectionError> {
    let root = f.statement(keys::OWNER)?;
    let owner = root.as_ref().and_then(|r| r.find(keys::OWNER, f.src));
    let kind = owner.and_then(|o| read::scalar(o, keys::TYPE, f.src));
    let id = owner
        .and_then(|o| read::scalar_u32(o, keys::ID, f.src))
        .filter(|&id| id != NULL_ID);
    Ok(Bypass {
        owner: match (kind, id) {
            (Some(MEGASTRUCTURE_OWNER), Some(id)) => Owner::Megastructure(id),
            (Some(NATURAL_WORMHOLE_OWNER), Some(id)) => Owner::Wormhole(id),
            _ => Owner::Other,
        },
        linked_to: f.id(keys::LINKED_TO),
    })
}

fn country(f: &Fields) -> Result<Country, ProjectionError> {
    let fleets = f.statement(keys::FLEETS_MANAGER)?;
    let owned_fleets = fleets
        .as_ref()
        .and_then(|root| root.find(keys::FLEETS_MANAGER, f.src))
        .and_then(|manager| manager.find(keys::OWNED_FLEETS, f.src))
        .map(|owned| {
            owned
                .children()
                .iter()
                .filter_map(|entry| read::scalar_u32(entry, keys::FLEET, f.src))
                .filter(|&id| id != NULL_ID)
                .collect()
        })
        .unwrap_or_default();
    Ok(Country {
        owned_planets: f.ids(keys::OWNED_PLANETS)?,
        owned_fleets,
        owned_megastructures: f.ids(keys::OWNED_MEGASTRUCTURES)?,
    })
}

fn nebulae(src: &[u8], index: &Index) -> Result<Vec<Vec<u32>>, ProjectionError> {
    index
        .sections_named(keys::NEBULA)
        .map(|section| {
            let node = read::section_node(keys::NEBULA, section, src)?;
            Ok(node
                .children()
                .iter()
                .filter(|child| child.key_str(src) == Some(keys::GALACTIC_OBJECT))
                .filter_map(|child| child.scalar_str(src)?.parse().ok())
                .filter(|&id| id != NULL_ID)
                .collect())
        })
        .collect()
}

fn clusters(src: &[u8], index: &Index) -> Result<Vec<Vec<u32>>, ProjectionError> {
    let Some(section) = index.section(keys::CLUSTERS) else {
        return Ok(Vec::new());
    };
    let node = read::section_node(keys::CLUSTERS, section, src)?;
    Ok(node
        .children()
        .iter()
        .map(|cluster| {
            read::ids(cluster, keys::OBJECTS, src)
                .into_iter()
                .filter(|&id| id != NULL_ID)
                .collect()
        })
        .collect())
}
