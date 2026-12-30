//! A body's `planets.planet` entry, laid out or spawned, and the flags it carries.

use super::super::{Lines, NULL_DATE, coord, quoted};
use super::TimedItem;
use crate::keys;
use crate::projections::name::NameTemplate;

/// `carrier_binary_flags` of a star body and of any other body.
pub(crate) const STAR_CARRIER_FLAGS: u32 = 3;
const BODY_CARRIER_FLAGS: u32 = 1;
/// The `binary_flags` bits of a body: a name fixed by its layout, a model its layout set in
/// `entity_name`, `prevent_anomaly`, a ring and a moon. The game sets 64 beside any of them, and
/// writes no `binary_flags` when none is set. A model set by an event's `set_planet_entity` has no
/// bit 2, and the game draws `entity_name` either way.
pub(crate) const FIXED_NAME_FLAG: u32 = 1;
pub(crate) const ENTITY_NAME_FLAG: u32 = 2;
/// The bit the first survey after the start sets. A body its own empire lists from the start
/// lacks it, and a later survey by another empire leaves it off.
pub(crate) const SURVEYED_FLAG: u32 = 4;
pub(crate) const PREVENT_ANOMALY_FLAG: u32 = 8;
pub(crate) const ANY_FLAG: u32 = 64;
/// The bit `trigger_megastructure_icon = yes` sets on the body that shows a megastructure's
/// icon, a ring world's habitable section.
pub(crate) const MEGASTRUCTURE_ICON_FLAG: u32 = 16;
pub(crate) const RING_FLAG: u32 = 256;
pub(crate) const MOON_FLAG: u32 = 512;

/// What a body named in another's `moons` orbits: a planet, which makes it a moon, or a
/// star, which makes it that star's planet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Orbiting {
    Planet(u32),
    Star(u32),
}

impl Orbiting {
    /// Body `id`, a star or not.
    pub(crate) fn new(id: u32, star: bool) -> Self {
        match star {
            true => Self::Star(id),
            false => Self::Planet(id),
        }
    }

    pub fn id(self) -> u32 {
        match self {
            Self::Planet(id) | Self::Star(id) => id,
        }
    }

    /// Whether a body orbiting `parent` takes the moon bit: only a moon of a planet does,
    /// and a star's planet is written without it.
    pub(crate) fn moon_bit(parent: Option<Self>) -> bool {
        matches!(parent, Some(Self::Planet(_)))
    }
}

/// A `planets.planet` entry.
#[derive(Debug, Clone, PartialEq)]
pub struct PlanetEntry<'a> {
    pub id: u32,
    pub class: &'a str,
    pub size: u32,
    pub star: bool,
    pub name: &'a NameTemplate,
    /// Relative to the system's centre.
    pub x: f64,
    pub y: f64,
    pub system: u32,
    pub orbit: f64,
    /// The body it orbits, written as `moon_of`; `None` round the system's centre.
    pub moon_of: Option<Orbiting>,
    pub moons: &'a [u32],
    /// The name is the layout's own rather than one built from the system's.
    pub fixed_name: bool,
    pub ring: bool,
    /// Timed modifiers.
    pub modifiers: &'a [TimedItem<'a>],
    /// Planet features, each a `planet_modifier` line.
    pub features: &'a [&'a str],
    pub entity: u32,
    pub entity_name: Option<&'a str>,
    /// The picture shown in place of its class's.
    pub picture: Option<&'a str>,
    /// Its layout ran `prevent_anomaly = yes`.
    pub prevent_anomaly: bool,
    pub deposits: &'a [u32],
    /// Planet flags, each dated `flag_date`.
    pub flags: &'a [String],
    pub flag_date: &'a str,
}

/// The `planets.planet` entry of a planet a build effect spawns, as the game's
/// `spawn_planet` and `spawn_habitat_effect` write one: a name it fixes, a model set by
/// `set_planet_entity`, which has no bit 2, the body it orbits in `moon_of` without the moon
/// bit, and the megastructure icon bit on a ring world's section that shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct SpawnedEntry<'a> {
    pub id: u32,
    pub class: &'a str,
    pub size: u32,
    pub name: &'a NameTemplate,
    /// The name is the effect's own rather than one a colony gave.
    pub fixed_name: bool,
    /// Relative to the system's centre.
    pub x: f64,
    pub y: f64,
    pub system: u32,
    /// Its distance from what it orbits.
    pub orbit: f64,
    /// The body it orbits; `None` round the system's centre.
    pub moon_of: Option<u32>,
    /// Planet flags, each dated `flag_date`.
    pub flags: &'a [String],
    pub flag_date: &'a str,
    pub entity_name: Option<&'a str>,
    pub megastructure_icon: bool,
    /// Which of the class's models it takes.
    pub entity: u32,
    /// The picture shown in place of its class's.
    pub picture: Option<&'a str>,
    pub prevent_anomaly: bool,
    pub ring: bool,
    /// Timed modifiers.
    pub modifiers: &'a [TimedItem<'a>],
    /// Planet modifiers.
    pub features: &'a [&'a str],
    pub deposits: &'a [u32],
}

pub fn spawned_entry(indent: &[u8], s: &SpawnedEntry<'_>) -> Vec<u8> {
    let bits = [
        (s.fixed_name, FIXED_NAME_FLAG),
        (s.megastructure_icon, MEGASTRUCTURE_ICON_FLAG),
        (s.prevent_anomaly, PREVENT_ANOMALY_FLAG),
        (s.ring, RING_FLAG),
    ];
    entry(
        indent,
        &Entry {
            binary_flags: with_any(&bits),
            deposits: s.deposits,
            moon_of: s.moon_of,
            modifiers: s.modifiers,
            features: s.features,
            flags: s.flags,
            flag_date: s.flag_date,
            entity: s.entity,
            entity_name: s.entity_name,
            picture: s.picture,
            ..Entry::new(s.id, s.class, s.size, s.name, (s.x, s.y), s.system, s.orbit)
        },
    )
}

/// One `planets.planet` entry, in the keys and order the game writes; an empty list, a
/// `None` and 0 binary flags write no line.
struct Entry<'a> {
    id: u32,
    class: &'a str,
    size: u32,
    name: &'a NameTemplate,
    /// Relative to the system's centre.
    at: (f64, f64),
    system: u32,
    orbit: f64,
    picture: Option<&'a str>,
    carrier_flags: u32,
    binary_flags: u32,
    moon_of: Option<u32>,
    moons: &'a [u32],
    modifiers: &'a [TimedItem<'a>],
    features: &'a [&'a str],
    /// Planet flags, each dated `flag_date`.
    flags: &'a [String],
    flag_date: &'a str,
    entity: u32,
    entity_name: Option<&'a str>,
    deposits: &'a [u32],
}

impl<'a> Entry<'a> {
    /// A body with nothing but its place, class, size and name.
    fn new(
        id: u32,
        class: &'a str,
        size: u32,
        name: &'a NameTemplate,
        at: (f64, f64),
        system: u32,
        orbit: f64,
    ) -> Self {
        Self {
            id,
            class,
            size,
            name,
            at,
            system,
            orbit,
            picture: None,
            carrier_flags: BODY_CARRIER_FLAGS,
            binary_flags: 0,
            moon_of: None,
            moons: &[],
            modifiers: &[],
            features: &[],
            flags: &[],
            flag_date: "",
            entity: 0,
            entity_name: None,
            deposits: &[],
        }
    }
}

fn entry(indent: &[u8], e: &Entry<'_>) -> Vec<u8> {
    let mut w = Lines::new(indent);
    w.open(0, &e.id.to_string());
    w.pair(1, keys::PLANET_CLASS, &quoted(e.class));
    w.pair(1, keys::PLANET_SIZE, &e.size.to_string());
    if let Some(picture) = e.picture {
        w.pair(1, keys::PICTURE, &quoted(picture));
    }
    w.pair(1, keys::CARRIER_BINARY_FLAGS, &e.carrier_flags.to_string());
    w.line(1, &format!("{}=", keys::NAME));
    w.name(1, e.name);
    if e.binary_flags != 0 {
        w.pair(1, keys::BINARY_FLAGS, &e.binary_flags.to_string());
    }
    w.coordinate(1, e.at, e.system, None);
    w.pair(1, keys::ORBIT, &coord(e.orbit));
    w.date(1, keys::LAST_BOMBARDMENT, NULL_DATE);
    if let Some(parent) = e.moon_of {
        w.pair(1, keys::MOON_OF, &parent.to_string());
    }
    if !e.moons.is_empty() {
        w.list(1, keys::MOONS, e.moons);
    }
    w.open(1, keys::PLANET_ORBITALS);
    w.close(1);
    w.pair(1, keys::BOMBARDMENT_DAMAGE, "0");
    if !e.modifiers.is_empty() {
        w.timed_modifiers(1, e.modifiers);
    }
    for feature in e.features {
        w.pair(1, keys::PLANET_MODIFIER, &quoted(feature));
    }
    if !e.flags.is_empty() {
        w.flags(1, e.flags, e.flag_date);
    }
    w.pair(1, keys::ENTITY, &e.entity.to_string());
    if let Some(name) = e.entity_name {
        w.pair(1, keys::ENTITY_NAME, &quoted(name));
    }
    if !e.deposits.is_empty() {
        w.list(1, keys::DEPOSITS, e.deposits);
    }
    w.close(0);
    w.into_bytes()
}

pub fn planet_entry(indent: &[u8], p: &PlanetEntry<'_>) -> Vec<u8> {
    let carrier_flags = if p.star {
        STAR_CARRIER_FLAGS
    } else {
        BODY_CARRIER_FLAGS
    };
    entry(
        indent,
        &Entry {
            carrier_flags,
            binary_flags: binary_flags(p),
            moon_of: p.moon_of.map(Orbiting::id),
            moons: p.moons,
            modifiers: p.modifiers,
            features: p.features,
            entity: p.entity,
            entity_name: p.entity_name,
            picture: p.picture,
            deposits: p.deposits,
            flags: p.flags,
            flag_date: p.flag_date,
            ..Entry::new(p.id, p.class, p.size, p.name, (p.x, p.y), p.system, p.orbit)
        },
    )
}

fn binary_flags(p: &PlanetEntry<'_>) -> u32 {
    let bits = [
        (p.fixed_name, FIXED_NAME_FLAG),
        (p.entity_name.is_some(), ENTITY_NAME_FLAG),
        (p.prevent_anomaly, PREVENT_ANOMALY_FLAG),
        (p.ring, RING_FLAG),
        (Orbiting::moon_bit(p.moon_of), MOON_FLAG),
    ];
    with_any(&bits)
}

/// The bits set, with the one the game sets beside any.
fn with_any(bits: &[(bool, u32)]) -> u32 {
    let flags: u32 = bits
        .iter()
        .filter(|(set, _)| *set)
        .map(|(_, bit)| bit)
        .sum();
    match flags {
        0 => 0,
        flags => flags | ANY_FLAG,
    }
}
