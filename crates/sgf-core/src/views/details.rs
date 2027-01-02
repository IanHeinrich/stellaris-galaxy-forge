//! The details view types every kind of document fills: a system's planets, starbases,
//! fleets, megastructures and dig sites as the inspector and the system view show them, what
//! a scenario's initializer adds to them, and a system as a megastructure's construction
//! scripts look at it. A save fills them from its tables, and game data from a scenario's
//! initializers.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub use crate::entity::facts::planet::BodyRole;
use crate::ops::BeltSpec;
use crate::projections::name::NameTemplate;
use crate::views::Flag;
pub use crate::views::body_spawn::{
    AddedModifier, AnomalyPrevention, BodySpawn, ClassPool, ClassRolls, DepositReplacement,
    DepositStep, OrbitFit, PoolClass, PoolEntry, SpawnClass, SpawnName, SpawnPool, SpawnRing,
    StatedAnomalies, StatedFeatures, UnknownClass,
};
pub use crate::views::spawn::{
    AmbientObject, AmbientPlace, CountRange, EffectModifier, InlineScriptUse, ListMember,
    NeighborSystem, RawStatement, RowOrigin, SourceLine, SpawnPlace, SpawnStar, StructureSpawn,
    SystemSpawn, UsageOdds, VariableUse,
};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FleetPresence {
    /// Every fleet in the system's `fleet_presence`, stations included.
    pub fleet_count: u32,
    /// Fleets whose `ship_class` is `shipclass_military` or `shipclass_military_special`.
    pub military_count: u32,
    /// Ships in those fleets.
    pub ship_count: u32,
    /// Summed `military_power` of those fleets.
    pub military_power: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SystemDetails {
    pub id: u32,
    pub resources: Vec<ResourceAmount>,
    pub planets: Vec<PlanetSummary>,
    pub starbase: Option<StarbaseSummary>,
    /// The starbases the system lists after `starbase`, in file order: deep-space citadels
    /// and orbital rings. Empty in a scenario.
    pub other_starbases: Vec<StarbaseSummary>,
    pub fleets: FleetPresence,
    /// In file order.
    pub fleets_present: Vec<FleetSummary>,
    pub megastructures: Vec<MegastructureSummary>,
    pub sites: Vec<ArchaeologySite>,
    pub with_game_data: bool,
    /// The system's `asteroid_belts`, in order.
    pub belts: Vec<BeltSpec>,
    /// A save's `inner_radius`; `None` in a scenario.
    pub inner_radius: Option<f64>,
    /// A save's natural wormholes and shroud tunnels, in file order; empty in a scenario.
    pub wormholes: Vec<WormholeSummary>,
    /// A save system's orbit lines, in the order it lists them; empty in a scenario.
    pub orbit_lines: Vec<OrbitLine>,
    /// What only a scenario system's initializer says of the system. `None` in a save.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub spawn: Option<SystemSpawn>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ResourceAmount {
    pub resource: String,
    pub amount: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlanetSummary {
    pub id: u32,
    pub class: String,
    pub name: NameTemplate,
    pub name_key: String,
    pub colonised: bool,
    pub capital: bool,
    pub habitable: Option<bool>,
    pub owner: Option<u32>,
    /// Orbits a planet: the role is [`BodyRole::Moon`].
    pub moon: bool,
    pub role: BodyRole,
    /// Owned by a `primitive` country.
    pub pre_ftl: bool,
    /// `planet_size`, the game's tile count. `None` for a scenario body whose size is a
    /// range, which its `layout` holds.
    pub size: Option<u32>,
    /// `orbit`: the radius around the star, or around the planet a moon orbits. `None`
    /// for a scenario's bodies, which the game places at generation.
    pub orbit: Option<f64>,
    /// The planet's own deposits summed per resource; the system's `resources` are the
    /// sum of these rows.
    pub deposits: Vec<ResourceAmount>,
    /// The same deposits as the save's own `deposit` keys with counts, beside the summed
    /// amounts: a feature or a blocker yields no resource but is still on the planet.
    pub deposit_keys: Vec<DepositCount>,
    pub pops: u32,
    /// The save's `moon_of`, kept even when that body is missing; in a scenario, the
    /// synthetic id of the body the moon was expanded under. A body with no parent orbits
    /// the system's centre.
    pub parent: Option<u32>,
    pub layout: Option<BodyLayout>,
    /// A save's ring bit in `binary_flags`; a scenario's `has_ring`, `None` when the
    /// initializer leaves it to the class's `chance_of_ring`.
    pub ring: Option<bool>,
    /// It has a line along its orbit: its class draws one, as every class does but those
    /// setting `orbit_lines = no`, or a scenario body's initializer gives it one with
    /// `has_independent_orbital_line`. `true` without game data.
    pub own_line: bool,
    /// The system's orbit line at its orbit about what it orbits, which stays when its class
    /// draws none or it goes. `None` when there is none, and in a scenario.
    pub kept_line: Option<u32>,
    /// The star class a star body is drawn as: the one whose only star is its class, else
    /// its system's. `None` for any other body, and without game data.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub star_class: Option<String>,
    /// The game draws the body's class: a random class, a planet list, or another key the
    /// install defines no planet class for, such as `ideal_planet_class`. `false` in a save.
    pub drawn: bool,
    /// The modifier names of the planet's permanent `timed_modifier` items (negative `days`):
    /// the shape a terraforming candidate modifier is written in, whatever the planet's
    /// class now says. `None` for a scenario's bodies, which carry no save-persisted
    /// modifiers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub permanent_modifiers: Option<Vec<String>>,
    /// The category of the anomaly the planet holds, its `anomaly`, which is also its
    /// localisation key. `None` for a planet with none, and for a scenario's bodies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub anomaly: Option<String>,
    /// The planet's flags, in file order. `None` for a scenario's bodies, whose flags its
    /// initializer sets as the game rolls them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub flags: Option<Vec<Flag>>,
    /// A save's `entity`: which of its class's numbered models the planet has, from 0, kept
    /// while it has one of its own. Past the class's `models` after some class changes. `None`
    /// for a scenario's bodies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub entity: Option<u32>,
    /// A save's `entity_name`: the model the planet is drawn as, in place of its class's.
    /// `None` for a planet with none, and for a scenario's bodies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub entity_name: Option<String>,
    /// Its owner's graphical culture, which a habitat or a ring world segment is drawn in.
    /// `None` for a planet with no owner or an owner with none, and for a scenario's bodies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub culture: Option<String>,
    /// What only a scenario body's initializer says of it. `None` in a save.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub spawn: Option<BodySpawn>,
}

/// One of a save system's orbit lines: a circle the game draws at `orbit` about the system's
/// centre or about a body, standing apart from every body, so it stays when a body's class
/// changes or the body goes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OrbitLine {
    pub id: u32,
    pub orbit: f64,
    /// The body it is drawn about, its `moon_of`; `None` about the system's centre.
    pub around: Option<u32>,
    /// Its `coordinate`: the point it is drawn about, the body's when it was written, or 0, 0.
    pub at: (f64, f64),
}

impl OrbitLine {
    /// Whether it is drawn at `orbit` about `around`, a body or the centre, as near as a
    /// stored orbit is to the point it was written from.
    pub fn at(&self, orbit: f64, around: Option<u32>) -> bool {
        self.around == around
            && (self.orbit - orbit).abs() <= crate::projections::geometry::STORED_ORBIT_SLACK
    }
}

/// A number an initializer may leave to a draw: `min == max` when it is fixed,
/// and always in a save.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Bounds {
    pub min: f64,
    pub max: f64,
}

impl Bounds {
    /// A number with no range to draw from.
    pub fn fixed(value: f64) -> Self {
        Self {
            min: value,
            max: value,
        }
    }
}

/// Where the scene draws a body. Not `BodySpec`, which is what the add-system
/// writer emits.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BodyLayout {
    /// The drawn radius about the parent, or about the system's centre without
    /// one. `None` for a save body with neither an orbit nor a point. A scenario
    /// body with no distance lies 10 to 20 past the running orbit.
    pub orbit: Option<Bounds>,
    /// A save's `coordinate` x/y, system-relative. `None` in a scenario.
    pub at: Option<(f64, f64)>,
    /// `planet_size`: fixed in a save, the initializer's `size` in a scenario.
    pub size: Option<Bounds>,
    /// How far out from the running orbit an initializer steps it: its `orbit_distance`, or
    /// 10 to 20 without one. `None` in a save.
    pub orbit_step: Option<Bounds>,
    /// Its `orbit_angle`, the turn on from the angle of `turns_from`. `None` in a save, and
    /// when an initializer names no angle.
    pub angle_step: Option<Bounds>,
    /// The body before it in its initializer's walk, whose angle it turns on from. `None`
    /// for the first of a walk, which turns from the walk's start of 180°, and in a save.
    pub turns_from: Option<u32>,
}

/// One `deposit` key and how many of it the planet holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DepositCount {
    pub key: String,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct StarbaseSummary {
    pub id: u32,
    pub level: String,
    /// The entry's `type` key: `starbase_outpost`, `swaystation_research` …; empty when
    /// the entry names none, as a scenario's synthesised starbase does.
    pub kind: String,
    pub name: NameTemplate,
    pub name_key: String,
    pub owner: Option<u32>,
    /// Module and building keys in save order.
    pub modules: Vec<String>,
    pub buildings: Vec<String>,
    /// A `shipyard` module: the starbase can build ships.
    pub shipyard: bool,
    /// The `station` ship's hull; both are zero when the entry names no station.
    pub hull: f64,
    pub max_hull: f64,
    /// Where the station stands, relative to the system's centre. In a scenario, where the
    /// game puts a main starbase beside the star, `None` when the star's size is not known.
    pub at: Option<(f64, f64)>,
    /// The planet the station orbits, as its fleet names it; an orbital ring's is the planet
    /// it rings. `None` in a scenario.
    pub planet: Option<u32>,
    /// The `station` ship's `graphical_culture`; `None` in a scenario.
    pub culture: Option<String>,
    /// What only a scenario's initializer says of it. `None` in a save.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub spawn: Option<StructureSpawn>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FleetSummary {
    pub id: u32,
    pub name: NameTemplate,
    pub name_key: String,
    /// From `country.fleets_manager.owned_fleets`.
    pub owner: Option<u32>,
    /// `ship_class` is `shipclass_military` or `shipclass_military_special`.
    pub military: bool,
    pub military_power: f64,
    pub ships: u32,
    /// A ship carries a weapon in a `PLANET_KILLER` slot: a colossus, whose power the game
    /// shows as a skull. Only looked up when the fleet's power is zero.
    pub planet_killer: bool,
    /// `cached_disabled_ships`: ships knocked out (by an event or in battle).
    pub disabled_ships: u32,
    /// The fleet's ships counted by `ship_size`, in order of first appearance; each hull
    /// is reached through `ship_design_implementation`.
    pub ship_sizes: Vec<ShipSizeCount>,
    /// What the fleet is doing: the one child key of `current_order`
    /// (`survey_planet_order`, `orbit_planet_order`), absent when it is idle.
    pub order: Option<String>,
    /// The resources a mining or research station gathers: what the deposits of the planet
    /// naming it as `shipclass_orbital_station` produce, in deposit order without repeats.
    /// Filled when the system is resolved; empty for any other fleet.
    pub works: Vec<String>,
    /// `movement_manager.coordinate` x/y, relative to the system's centre. `None` when the
    /// save writes none, or puts the fleet in another system or between two.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub at: Option<(f64, f64)>,
    /// Where a fleet on its way is going next in this system: the first point of its `path`
    /// here, which is the system's edge for one that is leaving, else its target. `None` for a
    /// fleet that stands still.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub heading: Option<(f64, f64)>,
    /// `settings.is_boss`: a guardian.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub boss: bool,
    /// The fleet is a station: a starbase, an orbital ring, or a mining or research station.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub station: bool,
    /// The body it is in orbit of: `movement_manager.orbit.orbitable.planet`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub orbits: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ShipSizeCount {
    pub key: String,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MegastructureSummary {
    pub id: u32,
    /// The `type`, e.g. `ring_world_ruined`.
    pub kind: String,
    pub owner: Option<u32>,
    /// The planet it orbits, when it orbits one.
    pub planet: Option<u32>,
    /// `coordinate` x/y, relative to the system's centre. The game writes a row tied to a body
    /// at that body's coordinate, and adds the type's `entity_offset` only where it draws it.
    pub at: Option<(f64, f64)>,
    /// The graphical culture its model is drawn in: the row's `graphical_culture`, else its
    /// owner's; `None` when neither names one.
    pub culture: Option<String>,
    /// Its planet has the planet flag `megastructure`, and not from a Galactic Hall: the
    /// structure made the planet, as a cosmogenesis world's did, and stays on it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub made_body: bool,
    /// What only a scenario's initializer says of it. `None` in a save.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub spawn: Option<StructureSpawn>,
}

/// One `natural_wormholes` entry standing in the system: a wormhole, or a shroud tunnel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WormholeSummary {
    /// The `natural_wormholes` id.
    pub id: u32,
    /// The `bypasses` entry it stands for.
    pub bypass: u32,
    /// That bypass's `type`, such as `wormhole` or `shroud_tunnel`; empty when the save holds no
    /// such bypass. Only a `wormhole` can be moved.
    pub kind: String,
    /// The system its bypass's `linked_to` stands in.
    pub partner: Option<u32>,
    /// `coordinate` x/y, relative to the system's centre. A wormhole has no orbit.
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ArchaeologySite {
    pub id: u32,
    /// The `type`, e.g. `site_tiyanki_graveyard`.
    pub kind: String,
    pub planet: u32,
}

/// A system as a megastructure's construction scripts look at it: each body's class,
/// whether it is a star, a moon or a colony, and the deposits, timed modifiers and planet
/// flags it has, with the system's own timed modifiers and flags.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConstructionSite {
    pub system: u32,
    /// The system's own timed modifiers.
    pub modifiers: Vec<String>,
    /// The system's star flags.
    pub flags: Vec<String>,
    /// The system's bodies, in the order it lists them.
    pub bodies: Vec<SiteBody>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SiteBody {
    pub id: u32,
    pub class: String,
    pub star: bool,
    pub moon: bool,
    /// The body has an owner.
    pub colony: bool,
    /// Its deposits' types, in the order it lists them.
    pub deposits: Vec<String>,
    pub modifiers: Vec<String>,
    pub flags: Vec<String>,
}
