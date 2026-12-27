//! A random star system rolled from the install's own rules: the initializer, star class,
//! planet classes, rings, asteroid belts and deposits a fresh galaxy would draw, as the
//! spec [`sgf_core::ops::Op::AddSystemFromSpec`] writes. The same seed, star class or layout,
//! abundance and install give the same spec.

use sgf_core::message::Message;
use sgf_core::ops::{
    PrimaryName, SpecAnomaly, SpecBody, SpecDigSite, SpecEventTarget, SpecTarget, SystemAdd,
    SystemExtras, SystemSpec,
};

use crate::GameData;
use crate::generate::body_effects::Planted;
use crate::generate::layouts::{
    Eligibility, SaveFacts, USAGE, Unsupported, converted, eligibility, star_blocks,
};
use crate::generate::multi_star::{Filed, file_star_class};
use crate::initializers::Initializer;
use crate::rng::Rng;
use bodies::{Deposits, rolled_belt};
use choose::roll_star;
use roller::Roller;
use walker::Planets;

mod apart;
mod bodies;
pub mod body_effects;
mod choose;
mod cluster;
pub mod deposit_roll;
pub mod layouts;
mod megastructure;
pub mod menu;
pub mod multi_star;
pub mod naming;
pub mod picks;
mod placing;
mod roller;
mod ruin;
mod save;
pub mod summary;
mod varies;
mod walker;

pub(crate) use bodies::belt;
pub use bodies::{BodyRoll, DEPOSIT_EFFECTS, body_classes, roll_body};
pub(crate) use choose::{layouts_for, star_pick_layouts};
pub use choose::{star_class_odds, star_classes};
pub use cluster::{ClusterMember, ClusterRoll, RolledCluster, cluster_op, roll_cluster};
pub use megastructure::{
    AddSpot, HostMoons, HostMoonsFit, MegastructureFit, Planned, Refusal, habitat_op,
    megastructure_fits, megastructure_op, ring_world_op,
};
pub(crate) use megastructure::{SpawnedAt, layout_structures, spawned_row};
pub use placing::{PlacedSystem, Placing};
pub(crate) use save::model_built;
pub use save::{
    BodyAsk, BuiltSystem, ForSaveError, Pick, PickAt, StarCount, SystemAsk, SystemPick,
    added_among, body_for_save, for_save, for_save_many, joined_op, pick_op, reroll, settle_name,
    special_op, systems_op,
};

/// Separates the deposit draw from the system draw of the same seed.
const DEPOSIT_STREAM: u64 = 0x6465_706F;

/// Separates the ring draw from the system draw of the same seed.
const RING_STREAM: u64 = 0x7269_6E67;

/// Separates the draw of a ranged belt radius from the system draw of the same seed.
const BELT_STREAM: u64 = 0x6265_6C74;

/// The `class` of the star classes the game names from its black hole names.
const BLACK_HOLE: &str = "black_hole";

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum GenerateError {
    NoInitializer,
    NoLayoutFor(String),
    UnknownLayout(String),
    Unsupported(String, Unsupported),
    NotPlain(String),
    UnknownStar(String),
    NoStar(String),
    NoStarBody(String),
    UnknownPlanetClass(String),
    NoPlanetClass(f64),
    NoSize(String),
    NoStars,
    NotAStar(String),
    NoClassFor(usize),
    NotFileable(String),
    StarCount {
        layout: String,
        blocks: usize,
        stars: usize,
    },
    NoArrangement(usize),
}

impl GenerateError {
    /// Why no system could be rolled, as the player reads it; `Display` is its English.
    pub fn message(&self) -> Message {
        match self {
            Self::NoInitializer => {
                Message::new("errors.generate.no_initializer").arg("usage", USAGE)
            }
            Self::NoLayoutFor(class) => Message::new("errors.generate.no_layout_for")
                .arg("usage", USAGE)
                .arg("class", class),
            Self::UnknownLayout(layout) => {
                Message::new("errors.generate.unknown_layout").arg("layout", layout)
            }
            Self::Unsupported(layout, why) => Message::new("errors.generate.unsupported")
                .arg("layout", layout)
                .arg("why", why.message()),
            Self::NotPlain(layout) => {
                Message::new("errors.generate.not_plain").arg("layout", layout)
            }
            Self::UnknownStar(star) => {
                Message::new("errors.generate.unknown_star").arg("star", star)
            }
            Self::NoStar(list) => Message::new("errors.generate.no_star").arg("list", list),
            Self::NoStarBody(class) => {
                Message::new("errors.generate.no_star_body").arg("class", class)
            }
            Self::UnknownPlanetClass(class) => {
                Message::new("errors.generate.unknown_planet_class").arg("class", class)
            }
            Self::NoPlanetClass(orbit) => {
                Message::new("errors.generate.no_planet_class").arg("orbit", orbit.to_string())
            }
            Self::NoSize(class) => Message::new("errors.generate.no_size").arg("class", class),
            Self::NoStars => Message::new("errors.generate.no_stars"),
            Self::NotAStar(class) => Message::new("errors.generate.not_a_star").arg("class", class),
            Self::NoClassFor(n) => Message::new("errors.generate.no_class_for").count(*n),
            Self::NotFileable(class) => {
                Message::new("errors.generate.not_fileable").arg("class", class)
            }
            Self::StarCount {
                layout,
                blocks,
                stars,
            } => Message::new("errors.generate.star_count")
                .arg("layout", layout)
                .count(*blocks)
                .arg("stars", *stars),
            Self::NoArrangement(n) => Message::new("errors.generate.no_arrangement")
                .arg("usage", USAGE)
                .count(*n),
        }
    }
}

impl std::fmt::Display for GenerateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.message().fmt(f)
    }
}

/// A system named `name` at (`x`, `y`) with no lanes, rolled from `seed`. Without a
/// `star_class` it is drawn from the plain layouts. With one, the star is that class and
/// each layout that makes it is drawn as often as it would roll it: its odds times the
/// class's share of its star list. The plain layouts are drawn for a class they make, and
/// the [`generic`] special layouts for a class only they make, so a draw never gives a
/// named or capped layout. A class only a mod's unplaced layouts are made for draws among
/// them evenly, whatever odds they write, since only an event places them. Every body
/// rolls its deposits at `abundance`, the save's Resource Abundance, and then runs its
/// layout's deposit effects.
/// A layout with a fixed system name gives the system that name in place of `name`.
pub fn generate(
    gd: &GameData,
    seed: u64,
    name: &str,
    at: (f64, f64),
    star_class: Option<&str>,
    abundance: f64,
) -> Result<SystemSpec, GenerateError> {
    if let Some(class) = star_class
        && gd.star_classes.get(class).is_none()
    {
        return Err(GenerateError::UnknownStar(class.to_owned()));
    }
    let missing = || match star_class {
        Some(class) => GenerateError::NoLayoutFor(class.to_owned()),
        None => GenerateError::NoInitializer,
    };
    let draw = Draw {
        seed,
        star_class,
        stars: None,
        stars_only: false,
        abundance,
        save: None,
    };
    draw_among(gd, layouts_for(gd, star_class), &draw, name, at, missing).map(|add| add.spec)
}

/// A system of `stars` stars named `name` at `at`, rolled from `seed` as [`generate`] rolls one
/// of no class, drawn among the plain layouts that place that many stars at their odds, its
/// class drawn from the layout's list. No star stands over another or against it.
pub fn generate_stars(
    gd: &GameData,
    seed: u64,
    name: &str,
    at: (f64, f64),
    stars: usize,
    abundance: f64,
) -> Result<SystemAdd, GenerateError> {
    let layouts: Vec<_> = layouts_for(gd, None)
        .into_iter()
        .filter(|(init, _)| star_blocks(init) == stars)
        .collect();
    apart::apart(gd, seed, |seed| {
        let draw = Draw {
            seed,
            star_class: None,
            stars: None,
            stars_only: false,
            abundance,
            save: None,
        };
        draw_among(gd, layouts.clone(), &draw, name, at, || {
            GenerateError::NoArrangement(stars)
        })
    })
}

/// A system built from one of `layouts`, drawn by weight from `draw`'s seed; `missing` when
/// there is none to draw.
fn draw_among(
    gd: &GameData,
    layouts: Vec<(&Initializer, f64)>,
    draw: &Draw<'_>,
    name: &str,
    at: (f64, f64),
    missing: impl FnOnce() -> GenerateError,
) -> Result<SystemAdd, GenerateError> {
    let mut rng = Rng::new(draw.seed);
    let Some(&init) = rng.weighted(&layouts) else {
        return Err(missing());
    };
    build(gd, init, rng, draw, name, at)
}

/// A system the builder makes: the plain layout `built.layout` with the planet classes
/// `built.stars` in its `class = star` blocks, in order, named `name` at `at` and rolled from
/// `seed` as [`generate`] rolls a layout. Its star class is `built.star_class` when given,
/// else the one [`file_star_class`] files the stars under. Without `built.planets` it holds its
/// stars alone; with them, each star keeps as many of its planets as its own class's range draws
/// and draws their classes at that class's odds. Each star rolls its deposits as its
/// own class. No star stands over another or against it. Refused for a layout that is not plain, a
/// count of stars other than its star blocks, and as [`file_star_class`] refuses.
pub fn generate_built(
    gd: &GameData,
    seed: u64,
    name: &str,
    at: (f64, f64),
    built: &BuiltSystem,
    abundance: f64,
) -> Result<(SystemAdd, Filed), GenerateError> {
    let init = gd
        .initializers
        .get(&built.layout)
        .ok_or_else(|| GenerateError::UnknownLayout(built.layout.clone()))?;
    if eligibility(gd, init) != Eligibility::Plain {
        return Err(GenerateError::NotPlain(built.layout.clone()));
    }
    let blocks = star_blocks(init);
    if blocks != built.stars.len() {
        return Err(GenerateError::StarCount {
            layout: built.layout.clone(),
            blocks,
            stars: built.stars.len(),
        });
    }
    let filed = file_star_class(gd, &built.stars, built.star_class.as_deref())?;
    let add = apart::apart(gd, seed, |seed| {
        let draw = Draw {
            seed,
            star_class: Some(&filed.class),
            stars: Some(&built.stars),
            stars_only: !built.planets,
            abundance,
            save: None,
        };
        build(gd, init, Rng::new(seed), &draw, name, at)
    })?;
    Ok((add, filed))
}

/// A system of the plain or special layout `layout` for `save`, rolled as [`generate`]
/// rolls one, whose DLC answers an `if` of its bodies' effects: Larionessi Refuge's relic
/// world stays one only with Ancient Relics.
pub fn generate_layout_for(
    gd: &GameData,
    save: &SaveFacts,
    seed: u64,
    name: &str,
    at: (f64, f64),
    layout: &str,
    abundance: f64,
) -> Result<SystemSpec, GenerateError> {
    layout_system_for(gd, save, seed, name, at, layout, abundance).map(|add| add.spec)
}

/// [`generate_layout_for`]'s system with what the layout's script plants beside its
/// bodies: the anomalies and dig sites its bodies' effects make and the global event targets
/// they and the system's own `init_effect` save.
pub fn layout_system_for(
    gd: &GameData,
    save: &SaveFacts,
    seed: u64,
    name: &str,
    at: (f64, f64),
    layout: &str,
    abundance: f64,
) -> Result<SystemAdd, GenerateError> {
    let init = gd
        .initializers
        .get(layout)
        .ok_or_else(|| GenerateError::UnknownLayout(layout.to_owned()))?;
    if let Eligibility::Unsupported(why) = eligibility(gd, init) {
        return Err(GenerateError::Unsupported(layout.to_owned(), why));
    }
    let draw = Draw {
        seed,
        star_class: None,
        stars: None,
        stars_only: false,
        abundance,
        save: Some(save),
    };
    build(gd, init, Rng::new(seed), &draw, name, at)
}

/// What a system is rolled from beside its layout: the seed, the star class asked for, the
/// planet classes of its `class = star` blocks when they are chosen, the save's Resource
/// Abundance, and the save whose DLC answers the bodies' `if`s.
struct Draw<'a> {
    seed: u64,
    star_class: Option<&'a str>,
    stars: Option<&'a [String]>,
    /// Only the star bodies are placed: no planets, moons or belts.
    stars_only: bool,
    abundance: f64,
    save: Option<&'a SaveFacts>,
}

fn build(
    gd: &GameData,
    init: &Initializer,
    mut rng: Rng,
    draw: &Draw<'_>,
    name: &str,
    (x, y): (f64, f64),
) -> Result<SystemAdd, GenerateError> {
    let seed = draw.seed;
    let star_class = match draw.star_class.and_then(|class| gd.star_classes.get(class)) {
        Some(fixed) => fixed,
        None => roll_star(gd, init, &mut rng)?,
    };
    let mut roller = Roller {
        gd,
        star_class,
        stars: draw.stars.map(<[String]>::to_vec),
        stars_only: draw.stars_only,
        shares: draw.stars.map(|_| Vec::new()),
        about: 0,
        rng,
        rings: Rng::new(seed ^ RING_STREAM),
        star_blocks: 0,
        star_named_by_class: false,
    };
    let Planets {
        star: rolled_star,
        star_name,
        planets: rolled_planets,
    } = roller.bodies(&init.planets)?;
    let mut deposits = Deposits {
        gd,
        abundance: draw.abundance,
        rng: Rng::new(seed ^ DEPOSIT_STREAM),
        save: draw.save,
        planted: Vec::new(),
        saved: Vec::new(),
    };
    let (star, planets) = deposits.give(rolled_star, rolled_planets);
    let spec = SystemSpec {
        name: init.display_name.as_deref().unwrap_or(name).to_owned(),
        literal: false,
        x,
        y,
        star_class: star_class.key.clone(),
        initializer: init.name.clone(),
        capped: init.max_instances.is_some(),
        star_name: match (star_name, roller.star_named_by_class) {
            (Some(name), _) => PrimaryName::Named(name),
            (None, true) => PrimaryName::System,
            (None, false) => PrimaryName::Lettered,
        },
        star,
        planets,
        belts: {
            let mut radii = Rng::new(seed ^ BELT_STREAM);
            init.asteroid_belts
                .iter()
                .filter(|_| !roller.stars_only)
                .filter_map(|b| rolled_belt(b, &mut radii))
                .collect()
        },
        flags: init
            .flags
            .iter()
            .filter(|flag| converted(init).is_none_or(|layout| layout.keeps(flag)))
            .cloned()
            .collect(),
        lanes: Vec::new(),
    };
    let extras = extras(gd, init, deposits.planted, &deposits.saved)?;
    Ok(SystemAdd { spec, extras })
}

/// What `init`'s script plants beside the system's bodies, `planted` holding what each
/// body's effects planted and whether its block is a star's: its anomalies, its dig sites
/// but those of a type the install gives no first stage and those on a star, which takes
/// none, the global event targets its bodies and the system's own `init_effect` save, and the
/// megastructures its own `init_effect` spawns, a row on a saved event target standing on the
/// last body of `saved` that saves it. Refused as the judge refuses the layout when it spawns
/// a row the add cannot write, or one on an event target no body of the roll saves.
fn extras(
    gd: &GameData,
    init: &Initializer,
    planted: Vec<(SpecBody, bool, Planted)>,
    saved: &[(SpecBody, Vec<String>)],
) -> Result<SystemExtras, GenerateError> {
    let refused = |why| GenerateError::Unsupported(init.name.clone(), why);
    let structures = layout_structures(gd, init).map_err(refused)?;
    let mut extras = SystemExtras::default();
    for row in structures.rows {
        let body = match row.at {
            SpawnedAt::Star => Some(SpecBody::Star),
            SpawnedAt::Saved(token) => saved
                .iter()
                .rev()
                .find(|(_, names)| names.iter().any(|name| name == token))
                .map(|(body, _)| Some(*body))
                .ok_or_else(|| refused(Unsupported::Megastructure))?,
            SpawnedAt::Centre => None,
        };
        extras
            .megastructures
            .push(spawned_row(gd, row.def, body, row.culture));
    }
    extras.ring_world = structures.ring.map(|(_, ring)| ring);
    for (body, star, planted) in planted {
        extras.anomalies.extend(
            planted
                .anomalies
                .into_iter()
                .map(|category| SpecAnomaly { body, category }),
        );
        if !star {
            extras
                .dig_sites
                .extend(planted.dig_sites.into_iter().filter_map(|site_type| {
                    let difficulty = gd.dig_site_start(&site_type)?;
                    Some(SpecDigSite {
                        body,
                        site_type,
                        difficulty,
                        days: Some(gd.dig_site_days),
                    })
                }));
        }
        extras
            .event_targets
            .extend(
                planted
                    .event_targets
                    .into_iter()
                    .map(|name| SpecEventTarget {
                        target: SpecTarget::Body(body),
                        name,
                    }),
            );
    }
    extras
        .event_targets
        .extend(init.saves_targets.iter().map(|name| SpecEventTarget {
            target: SpecTarget::System,
            name: name.clone(),
        }));
    Ok(extras)
}
