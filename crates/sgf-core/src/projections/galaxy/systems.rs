//! One system of the graph: its position, star class, hyperlanes and owner.

use std::collections::{BTreeSet, HashMap, HashSet};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::entity::facts::planet::{is_asteroid_class, is_star_class};
use crate::format::scenario::FeZone;
use crate::projections::galaxy::marauder::MarauderRole;
use crate::projections::galaxy::{SpawnModifier, SpawnScript, display_template};
use crate::projections::name::NameTemplate;
use crate::views::Flag;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Lane {
    pub to: u32,
    /// Travel-time length. The generator writes `floor(distance)` as an integer; lanes added
    /// by events carry the exact distance as a decimal (`14.03876`). Ops preserve the form of
    /// the entry they rewrite.
    pub length: f64,
    pub bridge: bool,
    /// Whether `length` differs from [`lane_length`]; set by [`mark_stale`], not by
    /// extraction, because the other end's position is needed to measure it.
    pub stale: bool,
}

/// The length rule: `length = floor(euclidean distance)`, as the generator writes it.
pub fn lane_length((ax, ay): (f64, f64), (bx, by): (f64, f64)) -> f64 {
    (ax - bx).hypot(ay - by).floor()
}

/// Re-measure the lanes of `ids` and of the systems they lead to, which is every lane
/// a move of `ids` can have changed: staleness depends on the two ends alone. A lane to
/// itself, which no length rule measures, and one to a system the save does not hold are
/// never stale.
pub(super) fn mark_stale(systems: &mut HashMap<u32, SystemNode>, ids: &[u32]) {
    let mut affected: BTreeSet<u32> = BTreeSet::new();
    for id in ids {
        if let Some(system) = systems.get(id) {
            affected.insert(*id);
            affected.extend(system.lanes.iter().map(|lane| lane.to));
        }
    }
    let marked: Vec<(u32, Vec<bool>)> = affected
        .iter()
        .filter_map(|id| {
            let system = systems.get(id)?;
            let stale = system
                .lanes
                .iter()
                .map(|lane| {
                    lane.to != system.id
                        && system.knows_place()
                        && !system.unread.lengths.contains(&lane.to)
                        && systems.get(&lane.to).is_some_and(|other| {
                            other.knows_place()
                                && lane.length != lane_length(system.position(), other.position())
                        })
                })
                .collect();
            Some((*id, stale))
        })
        .collect();
    for (id, stale) in marked {
        if let Some(system) = systems.get_mut(&id) {
            for (lane, stale) in system.lanes.iter_mut().zip(stale) {
                lane.stale = stale;
            }
        }
    }
}

/// One system's custom connection flags, exactly as the file has them: whether it takes
/// custom connections for the zone it anchors, the id it takes them under, and the ids
/// it links to, ascending.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FeLinkFlags {
    pub custom: bool,
    pub id: Option<u8>,
    pub to: Vec<u8>,
}

/// The parts of a save system's entry that can't be read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UnreadParts {
    /// Why its `coordinate` gives no point. Nobody knows where the system stands, and its `x`
    /// and `y` are 0.
    pub position: Option<String>,
    /// The systems its lanes with no readable `length` lead to. Such a lane has the length 0.
    pub lengths: Vec<u32>,
    /// How many of its `hyperlane` entries name no system, which leaves them out of `lanes`.
    pub lanes: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SystemNode {
    pub id: u32,
    pub name: NameTemplate,
    pub x: f64,
    pub y: f64,
    /// A save system's `coordinate.visual_height`, how far above or below the galactic
    /// plane the map draws its star: 3.65056 for a system the game's galaxy generation placed. `None` where
    /// the save writes none, as 3.x saves do, and for a scenario, whose `z` the game ignores.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub height: Option<f64>,
    pub star_class: String,
    pub lanes: Vec<Lane>,
    /// Index into `Galaxy::nebulae`.
    pub nebula: Option<usize>,
    pub bypass_ids: Vec<u32>,
    pub planet_count: u32,
    /// A save system's planets in the order it lists them, star bodies included: which of
    /// them are stars is the install's to say. `None` for a scenario.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub bodies: Option<Vec<SystemBody>>,
    pub initializer: String,
    /// What the initializer makes of the system for the marauders: a clan's home or one
    /// of its raid bases. Read the same way from a save and a scenario.
    pub marauder: Option<MarauderRole>,
    /// A scenario system's `spawn_weight = { base = N }`, the weight the generator gives
    /// this system when it places an empire. `None` when the statement states no `base`,
    /// which includes a `spawn_weight` carrying only `modifier` entries: those are script
    /// this editor does not read, so calling such a system's weight 0 would report it
    /// unspawnable when a country flag may well make it a start. Always `None` for a save.
    pub spawn_weight: Option<f64>,
    /// The `modifier` blocks the scenario system's `spawn_weight` holds, in file order.
    /// Their triggers are script this editor reads and never rewrites. Always empty for
    /// a save.
    pub spawn_modifiers: Vec<SpawnModifier>,
    /// The recognised meaning of a scripted weight source: what the scenario system's
    /// `spawn_weight` says through a script value its `add` names. `None` when it names
    /// none this editor reads, and always for a save.
    pub spawn_script: Option<SpawnScript>,
    /// The scenario system's `spawn_design`, the empire design the generator seats here;
    /// it ignores the spawn weight beside it. Always `None` for a save.
    pub spawn_design: Option<String>,
    /// The Paint a Galaxy fallen empire zone this scenario system anchors, read from the
    /// `set_star_flag`s of its `effect` block. Always `None` for a save.
    pub fe_zone: Option<FeZone>,
    /// The Paint a Galaxy wormhole pair this scenario system is one end of, read from
    /// the `painted_galaxy_wormhole_<n>` flag of its `effect` block. Always `None` for
    /// a save.
    pub wormhole_pair: Option<u32>,
    /// The Paint a Galaxy custom connection flags of this scenario system's `effect`
    /// block, read the same way `fe_zone` and `wormhole_pair` are. Default for a save.
    pub fe_link: FeLinkFlags,
    /// The systems this scenario system is `prevent_hyperlane`d from, ascending and
    /// deduplicated, mirrored on both ends. A pair can be both linked and prevented,
    /// which is the file's state, not one the projection collapses. Always empty for a
    /// save.
    pub prevented: Vec<u32>,
    /// Whether the scenario statement writes an axis as `{ min = a max = b }`, a range the
    /// generator picks in; `x` and `y` are then the midpoint the map plots, and a move
    /// fixes the axis to a point. Always false for a save.
    pub position_range: bool,
    /// What the scenario statement writes for an axis when that gives no number, such as a
    /// variable the file does not define; the map plots that axis at 0. Always `None` for a
    /// save.
    #[serde(skip)]
    #[ts(skip)]
    pub position_unread: Option<String>,
    /// The parts of a save system's entry that can't be read; none for a scenario.
    #[serde(skip)]
    #[ts(skip)]
    pub unread: UnreadParts,
    /// How many `effect` blocks the scenario statement holds; the game runs only the last.
    /// Always 0 for a save.
    #[serde(skip)]
    #[ts(skip)]
    pub effect_blocks: u32,
    /// A save system's flags, in file order (e.g. `guardian`, `hostile_system`); empty for a
    /// scenario.
    pub flags: Vec<Flag>,
    /// Owning country id: the owner of the system's first starbase, or else the owner of its
    /// `sector`. `None` when neither resolves.
    pub owner: Option<u32>,
    /// The first of a save system's `starbases`.
    #[serde(skip)]
    #[ts(skip)]
    pub(crate) first_starbase: Option<u32>,
    /// A save system's `sector`.
    #[serde(skip)]
    #[ts(skip)]
    pub(crate) sector: Option<u32>,
    /// A save system an op added since the file was opened, which can be removed, rolled
    /// again and renamed. Always false for a scenario.
    #[serde(default)]
    pub added: bool,
    /// A save system carrying the `turbulent_nebula` modifier, which the game gives a few
    /// nebula members at game start. Always false for a scenario.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub turbulent: bool,
    /// A scenario system whose `effect` block makes the game treat it as an empire's home.
    /// Always false for a save.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub home_system: bool,
}

/// One planet a save system lists: its `planet_class` and `planet_size`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SystemBody {
    pub class: String,
    /// `None` when the planet writes no size the editor can read.
    pub size: Option<u32>,
}

impl SystemNode {
    /// Whether the document says where the system stands. When it doesn't, nothing may be worked
    /// out from [`Self::position`].
    pub fn knows_place(&self) -> bool {
        self.unread.position.is_none()
    }

    /// Where the system stands.
    pub fn position(&self) -> (f64, f64) {
        (self.x, self.y)
    }

    /// See [`display_template`].
    pub fn display_name(&self) -> String {
        display_template(&self.name)
    }

    /// The names of the system's flags, in file order.
    pub fn flag_names(&self) -> Vec<String> {
        self.flags.iter().map(|flag| flag.name.clone()).collect()
    }

    /// Whether the system has the flag `name`.
    pub fn has_flag(&self, name: &str) -> bool {
        self.flags.iter().any(|flag| flag.name == name)
    }
}

/// What the loaded install says of stars and asteroids that neither a save nor a scenario writes
/// down. The default is what is known without an install: a body is a star or an asteroid by its
/// class's name, and no scenario system has a star class.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StarClasses {
    /// The planet classes the install flags as stars.
    pub bodies: Option<HashSet<String>>,
    /// The planet classes the install flags as asteroids.
    pub asteroids: Option<HashSet<String>>,
    /// The star class of a scenario system of each initializer that names one. An initializer
    /// that draws from a random list is not here: the game picks that star at generation.
    pub initializers: HashMap<String, String>,
    /// The star classes that don't show a model of `hiding`; none where that is not known.
    pub ordinary: HashSet<String>,
    /// The models the install gives planets and the stars drawn as planets are.
    pub hiding: HashSet<String>,
}

impl StarClasses {
    /// Whether a body of planet class `class` is a star.
    pub fn is_star_body(&self, class: &str) -> bool {
        match &self.bodies {
            Some(bodies) => bodies.contains(class),
            None => is_star_class(class),
        }
    }

    /// Whether a star of planet class `class` doesn't show `model`: it is blank or can't be seen.
    pub fn hides(&self, class: &str, model: &str) -> bool {
        self.ordinary.contains(class) && self.hiding.contains(model)
    }

    /// Whether a body of planet class `class` is an asteroid.
    pub fn is_asteroid(&self, class: &str) -> bool {
        match &self.asteroids {
            Some(asteroids) => asteroids.contains(class),
            None => is_asteroid_class(class),
        }
    }

    /// The star class a scenario system of `initializer` has; empty when the game picks it.
    pub fn drawn(&self, initializer: &str) -> &str {
        self.initializers
            .get(initializer)
            .map_or("", String::as_str)
    }
}

/// Give each scenario system in `systems` the star class `classes` names for it, since a
/// scenario writes none: its initializer decides.
pub(crate) fn draw_scenario_stars(systems: &mut HashMap<u32, SystemNode>, classes: &StarClasses) {
    for system in systems.values_mut() {
        let drawn = classes.drawn(&system.initializer);
        if system.star_class != drawn {
            system.star_class = drawn.to_owned();
        }
    }
}
