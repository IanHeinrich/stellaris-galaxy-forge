//! What a new save system is made of, fully resolved: every class, size, orbit and deposit
//! is chosen by the caller, and [`crate::ops::Op::AddSystemFromSpec`] writes it as given.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::message::Message;
use crate::ops::{BodyNaming, GivenName, NewBody, NewModifier, NewRingWorld};
use crate::projections::name::star_name_key;

/// One star system to add to a save.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct SystemSpec {
    /// The system's name key, which its star and planets are named after.
    pub name: String,
    /// `name` is a name as typed, written `literal=yes` in the system's own name and in every
    /// name made from it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<bool>", optional)]
    pub literal: bool,
    pub x: f64,
    pub y: f64,
    /// `sc_g`, `sc_m`, …
    pub star_class: String,
    /// `basic_init_01`, …
    pub initializer: String,
    /// The layout has `max_instances`, so the game counts it in
    /// `system_initializer_counter`, and so does the add.
    #[serde(default)]
    pub capped: bool,
    /// How the star is named.
    #[serde(default)]
    pub star_name: PrimaryName,
    /// The body at the centre, or off it at its orbit, written as a star whatever its kind.
    /// Its moons are its planets, written as a companion's are, and it has no name of its
    /// own: [`SystemSpec::star_name`] names it.
    pub star: BodySpec,
    /// The bodies about the centre, in this order: the planets numbered I, II, …, the
    /// asteroids named from the save's pool among them, and the companion stars.
    #[serde(default)]
    pub planets: Vec<BodySpec>,
    /// In the order the initializer lists them.
    #[serde(default)]
    pub belts: Vec<BeltSpec>,
    /// The star flags the layout's `flags` block sets (`unique_system`), which the game
    /// writes on the system dated as day one, as it dates the flags of a generated galaxy.
    #[serde(default)]
    pub flags: Vec<String>,
    /// The systems a hyperlane joins it to.
    #[serde(default)]
    pub lanes: Vec<u32>,
}

impl SystemSpec {
    /// Its bodies in the order the system lists them, which is the order an add gives them their
    /// slots in.
    pub(crate) fn order(&self) -> Vec<(SpecBody, &BodySpec)> {
        order(&self.star, &self.planets)
    }

    /// Where `body` stands in [`Self::order`]; `None` for a body the spec lacks.
    pub(crate) fn body_place(&self, body: SpecBody) -> Option<usize> {
        self.order().iter().position(|&(at, _)| at == body)
    }
}

/// The star followed by its planets, then each of `planets`, the bodies about the centre, followed
/// by what orbits it, each child followed by its own.
pub(crate) fn order<'a>(
    star: &'a BodySpec,
    planets: &'a [BodySpec],
) -> Vec<(SpecBody, &'a BodySpec)> {
    let mut out = vec![(SpecBody::Star, star)];
    satellites(&mut out, SpecStar::Primary, star);
    for (of, planet) in planets.iter().enumerate() {
        out.push((SpecBody::Planet { index: of }, planet));
        match planet.kind {
            BodyKind::Star => satellites(&mut out, SpecStar::Companion(of), planet),
            BodyKind::Planet | BodyKind::Asteroid => {
                let moons = planet.moons.iter().enumerate();
                out.extend(moons.map(|(index, moon)| (SpecBody::Moon { of, index }, moon)));
            }
        }
    }
    out
}

/// The planets of `star`, each followed by its moons, onto `out`.
fn satellites<'a>(out: &mut Vec<(SpecBody, &'a BodySpec)>, star: SpecStar, body: &'a BodySpec) {
    for (index, satellite) in body.moons.iter().enumerate() {
        out.push((SpecBody::Satellite { star, index }, satellite));
        out.extend(satellite.moons.iter().enumerate().map(|(moon, body)| {
            let at = SpecBody::SatelliteMoon {
                star,
                satellite: index,
                index: moon,
            };
            (at, body)
        }));
    }
}

/// How a system's own star is named.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub enum PrimaryName {
    /// `STAR_NAME_k_OF_n` after the system's name, lettered among its stars without a name
    /// of their own (see [`crate::projections::name::star_name_keys`]).
    #[default]
    Lettered,
    /// The system's name itself, as the game names a star its layout writes as a class
    /// (`class = pc_m_star`).
    System,
    /// A name of its own: a fixed one, `NAME_Alpha_Centauri_A`, or one as typed.
    Named(GivenName),
}

/// Which of the stars its system letters a star is: the `k`th of `n`, as the
/// `STAR_NAME_k_OF_n` it is named with says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct StarLetter {
    pub k: u32,
    pub n: u32,
}

impl StarLetter {
    /// The most stars a letter counts.
    const MOST: u32 = 99;

    /// The letter the name key `key` gives, when a spec can hold it.
    pub(crate) fn parse(key: &str) -> Option<Self> {
        let (k, n) = key.strip_prefix("STAR_NAME_")?.split_once("_OF_")?;
        let letter = Self {
            k: k.parse().ok()?,
            n: n.parse().ok()?,
        };
        (letter.counts() && letter.key() == key).then_some(letter)
    }

    pub(crate) fn key(self) -> String {
        star_name_key(self.k, self.n)
    }

    pub(crate) fn counts(self) -> bool {
        (1..=self.n).contains(&self.k) && self.n <= Self::MOST
    }
}

/// What a body of a spec is, which decides how it is named and what orbits it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub enum BodyKind {
    /// Numbered after what it orbits; its moons are lettered after it.
    #[default]
    Planet,
    /// Named from the save's pool of asteroid names and left out of the numbering.
    Asteroid,
    /// Of a class the install makes a star: a companion of the system's star, a layout's
    /// extra black hole, or a moon of a planet (Sol's Helios), written as any moon is. About
    /// the centre, its moons are its planets, numbered in roman numerals after it and
    /// written without the moon bit, and each may have moons of its own.
    Star,
}

impl BodyKind {
    fn is_planet(&self) -> bool {
        *self == Self::Planet
    }
}

/// A star, planet or moon.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct BodySpec {
    /// `pc_g_star`, `pc_gas_giant`, …
    pub class: String,
    pub size: u32,
    /// Distance from the body it orbits: the star, or a moon's planet.
    pub orbit: f64,
    /// Degrees.
    pub angle: f64,
    /// Which of the class's models the game draws.
    pub entity: u32,
    /// Deposit keys, `d_energy_5`, …
    #[serde(default)]
    pub deposits: Vec<String>,
    /// What orbits it, in this order, numbered but for those with a name of their own: a planet's
    /// moons lettered a, b, …, a star's planets numbered I, II, …. A moon has none, and a
    /// star orbits only the centre or, as a moon, a planet about it.
    #[serde(default)]
    pub moons: Vec<BodySpec>,
    /// A planet, an asteroid or a star.
    #[serde(default, skip_serializing_if = "BodyKind::is_planet")]
    #[ts(as = "Option<BodyKind>", optional)]
    pub kind: BodyKind,
    /// A name of its own, `NAME_Vermilion`, written as it is. A fixed one is left out of the
    /// numbering; any other was given in place of a numeral or letter, which no other body takes.
    /// Its moons are lettered after it.
    #[serde(default)]
    pub name: Option<GivenName>,
    /// The letter a star without a name of its own is written with, the system's own when
    /// [`SystemSpec::star_name`] letters it or one about the centre. `None` letters it among the
    /// spec's stars; only `keep_system` fills it, because a star keeps its letter when another
    /// is renamed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub star_letter: Option<StarLetter>,
    /// The model the game draws in place of the class's own,
    /// `previously_terraformed_planet_entity`, ….
    #[serde(default)]
    pub entity_name: Option<String>,
    /// The picture the game shows for the body in place of its class's, as
    /// `set_planet_entity = { picture = pc_junkheap }` sets it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub picture: Option<String>,
    /// No anomaly is rolled on it when it is surveyed, as `prevent_anomaly = yes` sets.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<bool>", optional)]
    pub prevent_anomaly: bool,
    /// Its timed modifiers and planet features, each held to the rules of
    /// [`crate::ops::Op::AddBodyModifier`].
    #[serde(default)]
    pub modifiers: Vec<NewModifier>,
    /// Drawn with a ring around it.
    #[serde(default)]
    pub ring: bool,
    /// The planet flags its layout sets, which the game writes on the body dated as day
    /// one, as it dates the star flags.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub flags: Vec<String>,
}

/// What the add-system writer takes of `spec`, standing at `orbit` and `angle`.
pub(crate) fn body_spec(spec: &NewBody, orbit: f64, angle: f64) -> BodySpec {
    BodySpec {
        class: spec.class.clone(),
        size: spec.size,
        orbit,
        angle,
        entity: spec.entity.unwrap_or(0),
        deposits: spec.deposits.clone(),
        entity_name: spec.entity_name.clone(),
        picture: spec.picture.clone(),
        ring: spec.ring,
        kind: match spec.naming {
            BodyNaming::Asteroid => BodyKind::Asteroid,
            _ => BodyKind::Planet,
        },
        name: match &spec.naming {
            BodyNaming::Named(given) => Some(given.clone()),
            BodyNaming::Numbered | BodyNaming::Asteroid => None,
        },
        modifiers: spec.modifiers.clone(),
        ..BodySpec::default()
    }
}

/// Where `body` stands: its orbit from (x, y), at its angle in degrees.
pub(crate) fn polar(x: f64, y: f64, body: &BodySpec) -> (f64, f64) {
    let angle = body.angle.to_radians();
    (x + body.orbit * angle.cos(), y + body.orbit * angle.sin())
}

/// An asteroid belt, drawn as a ring around the star.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct BeltSpec {
    /// `rocky_asteroid_belt`, `icy_asteroid_belt`, …
    pub kind: String,
    pub inner_radius: f64,
}

/// One system an add writes: its spec, and what goes beside its bodies: what its layout's own
/// script makes, or what a kept system had there, which the add writes with the op that writes
/// each.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SystemAdd {
    pub spec: SystemSpec,
    pub extras: SystemExtras,
}

impl From<SystemSpec> for SystemAdd {
    fn from(spec: SystemSpec) -> Self {
        Self {
            spec,
            extras: SystemExtras::default(),
        }
    }
}

/// What a layout's script plants on a new system's bodies, spawns beside them and saves as
/// global event targets, and what else a kept system comes with.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SystemExtras {
    pub anomalies: Vec<SpecAnomaly>,
    pub dig_sites: Vec<SpecDigSite>,
    pub event_targets: Vec<SpecEventTarget>,
    /// The `megastructures` rows its script spawns, in the order it spawns them.
    pub megastructures: Vec<SpecMegastructure>,
    /// The ring world whose rows its script spawns round the star.
    pub ring_world: Option<NewRingWorld>,
    /// A line on another at its orbit, or in a save with no table of lines, is left out.
    pub orbit_lines: Vec<SpecOrbitLine>,
    /// The system's inner radius in place of the one the add works out. One the system's bodies or
    /// belts reach past is left out.
    pub inner_radius: Option<f64>,
}

impl SystemExtras {
    pub fn is_empty(&self) -> bool {
        self.event_targets.is_empty() && !self.optional()
    }

    /// It holds something an add writes only when asked to: an anomaly, a dig site, a
    /// megastructure, an orbit line or an inner radius.
    pub fn optional(&self) -> bool {
        !(self.anomalies.is_empty()
            && self.dig_sites.is_empty()
            && self.megastructures.is_empty()
            && self.ring_world.is_none()
            && self.orbit_lines.is_empty()
            && self.inner_radius.is_none())
    }
}

/// A `megastructures` row of type `kind` the script spawns, finished, with no owner.
#[derive(Debug, Clone, PartialEq)]
pub struct SpecMegastructure {
    pub kind: String,
    pub at: SpecMegastructurePlace,
    /// The graphical culture it is drawn in; `None` for none.
    pub culture: Option<String>,
}

/// Where a [`SpecMegastructure`] stands.
#[derive(Debug, Clone, PartialEq)]
pub enum SpecMegastructurePlace {
    /// On a body of the spec, at its point: the body gets `body_flags`, and a body that is not
    /// a star is refused when `star_only`.
    Body {
        body: SpecBody,
        body_flags: Vec<String>,
        star_only: bool,
    },
    /// At its own point about the star, tied to no body.
    Free { x: f64, y: f64 },
}

/// A star of a [`SystemSpec`] that planets orbit: the system's own, or the companion at
/// `planets[index]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub enum SpecStar {
    Primary,
    Companion(usize),
}

impl SpecStar {
    /// What a refusal calls it: "the star", or "star 2" for the companion that is the second
    /// planet.
    fn named(self) -> Message {
        match self {
            Self::Primary => Message::new("errors.what.the_star"),
            Self::Companion(index) => {
                Message::new("errors.spec.companion").arg("index", ordinal(index))
            }
        }
    }
}

fn ordinal(index: usize) -> String {
    index.saturating_add(1).to_string()
}

/// A body of a [`SystemSpec`]: its star, the `index`th of its planets, the `index`th moon
/// of its `of`th planet, the `index`th planet of a star, or the `index`th moon of that
/// star's `satellite`th planet. Each is a place in a list of the spec, not an id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub enum SpecBody {
    Star,
    Planet {
        index: usize,
    },
    Moon {
        of: usize,
        index: usize,
    },
    Satellite {
        star: SpecStar,
        index: usize,
    },
    SatelliteMoon {
        star: SpecStar,
        satellite: usize,
        index: usize,
    },
}

impl SpecBody {
    /// What a refusal calls it: "moon 3 of planet 2".
    pub(crate) fn named(self) -> Message {
        match self {
            Self::Star => Message::new("errors.spec.star"),
            Self::Planet { index } => {
                Message::new("errors.spec.planet").arg("index", ordinal(index))
            }
            Self::Moon { of, index } => Message::new("errors.spec.moon")
                .arg("index", ordinal(index))
                .arg("planet", ordinal(of)),
            Self::Satellite { star, index } => Message::new("errors.spec.satellite")
                .arg("index", ordinal(index))
                .arg("star", star.named()),
            Self::SatelliteMoon {
                star,
                satellite,
                index,
            } => Message::new("errors.spec.satellite_moon")
                .arg("index", ordinal(index))
                .arg("planet", ordinal(satellite))
                .arg("star", star.named()),
        }
    }
}

/// An anomaly of `category` on a body of the spec.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct SpecAnomaly {
    pub body: SpecBody,
    pub category: String,
}

/// A dig site of `site_type` on a body of the spec, starting at `difficulty`, its first
/// stage's.
#[derive(Debug, Clone, PartialEq)]
pub struct SpecDigSite {
    pub body: SpecBody,
    pub site_type: String,
    pub difficulty: i32,
    /// How many days its first excavation waits, as [`crate::ops::Op::AddDigSite`]'s `days`.
    pub days: Option<u32>,
}

/// A line at `orbit` about a body of the spec, or about the system's centre, that stands apart from
/// every body.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
#[ts(export)]
pub struct SpecOrbitLine {
    pub orbit: f64,
    pub around: Option<SpecBody>,
}

/// What a global event target the script saves names: the system, or a body of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpecTarget {
    System,
    Body(SpecBody),
}

/// A global event target `name` the script saves.
#[derive(Debug, Clone, PartialEq)]
pub struct SpecEventTarget {
    pub target: SpecTarget,
    pub name: String,
}
