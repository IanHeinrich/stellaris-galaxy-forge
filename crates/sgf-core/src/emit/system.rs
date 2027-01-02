//! A new save system's statements in the shape the game writes a system it spawns by
//! script: the `galactic_object` entry, each body's `planets.planet` entry and each
//! deposit's `deposit` entry. `indent` is the entry's own indentation, copied from the
//! table it joins; every entry ends with the newline that separates it from what follows.

mod planet;

use super::{DEFAULT_SYSTEM_HEIGHT, Lines, coord, hyperlane_block, lane_entry, quoted};
use crate::keys;
use crate::ops::NewModifier;
use crate::projections::name::NameTemplate;
pub(crate) use planet::{
    ANY_FLAG, ENTITY_NAME_FLAG, FIXED_NAME_FLAG, MEGASTRUCTURE_ICON_FLAG, MOON_FLAG,
    PREVENT_ANOMALY_FLAG, RING_FLAG, SURVEYED_FLAG,
};
pub use planet::{Orbiting, PlanetEntry, SpawnedEntry, planet_entry, spawned_entry};

/// `deposit_holder.type` of a planet.
pub(crate) const PLANET_HOLDER: &str = "0";

/// A `galactic_object` entry.
#[derive(Debug, Clone, PartialEq)]
pub struct SystemEntry<'a> {
    pub id: u32,
    pub x: f64,
    pub y: f64,
    pub name: &'a NameTemplate,
    /// Every body, star first, in the order the system lists them.
    pub planets: &'a [u32],
    pub star_class: &'a str,
    /// `(to, length)`; no `hyperlane` block is written when empty.
    pub lanes: &'a [(u32, u32)],
    /// `(type, inner_radius)`; no `asteroid_belts` block is written when empty.
    pub belts: &'a [(&'a str, f64)],
    /// Star flags, each dated `flag_date`; no `flags` block is written when empty.
    pub flags: &'a [String],
    pub flag_date: &'a str,
    pub initializer: &'a str,
    pub inner_radius: f64,
    pub outer_radius: f64,
}

/// A `deposit` entry held by planet `holder`.
#[derive(Debug, Clone, PartialEq)]
pub struct DepositEntry<'a> {
    pub id: u32,
    pub kind: &'a str,
    pub holder: u32,
    /// `deposit_holder.type` of a planet.
    pub holder_type: &'a str,
}

pub fn system_entry(indent: &[u8], s: &SystemEntry<'_>) -> Vec<u8> {
    let mut w = Lines::new(indent);
    w.open(0, &s.id.to_string());
    w.coordinate(1, (s.x, s.y), crate::NULL_ID, Some(DEFAULT_SYSTEM_HEIGHT));
    w.line(1, &format!("{}=", keys::NAME));
    w.name(1, s.name);
    w.planets(1, s.planets);
    w.pair(1, keys::STAR_CLASS, &quoted(s.star_class));
    if !s.lanes.is_empty() {
        let key = w.indent(1);
        let entry = w.indent(2);
        let entries: Vec<u8> = s
            .lanes
            .iter()
            .flat_map(|&(to, length)| lane_entry(entry.as_bytes(), to, length, false))
            .collect();
        w.bytes(&hyperlane_block(key.as_bytes(), &entries));
    }
    if !s.belts.is_empty() {
        w.belts(1, s.belts);
    }
    if !s.flags.is_empty() {
        w.flags(1, s.flags, s.flag_date);
    }
    w.pair(1, keys::INITIALIZER, &quoted(s.initializer));
    w.pair(1, keys::INNER_RADIUS, &coord(s.inner_radius));
    w.pair(1, keys::OUTER_RADIUS, &coord(s.outer_radius));
    w.list(1, keys::STARBASES, &[crate::NULL_ID]);
    w.pair(1, keys::SECTOR, &crate::NULL_ID.to_string());
    w.pair(1, keys::INDEX, "0");
    w.pair(1, keys::STORM, &crate::NULL_ID.to_string());
    w.close(0);
    w.into_bytes()
}

/// A system's `planet=` lines, one per body, star first.
pub fn planet_lines(indent: &[u8], planets: &[u32]) -> Vec<u8> {
    let mut w = Lines::new(indent);
    w.planets(0, planets);
    w.into_bytes()
}

/// A system's `asteroid_belts` block of `(type, inner_radius)`.
pub fn belts_block(indent: &[u8], belts: &[(&str, f64)]) -> Vec<u8> {
    let mut w = Lines::new(indent);
    w.belts(0, belts);
    w.into_bytes()
}

/// One belt entry `{ type=".." inner_radius=N }` followed by the single-space line that
/// separates entries of an `asteroid_belts` block. `indent` is the entry's own indentation,
/// one tab deeper than `asteroid_belts`'s.
pub fn belt_entry(indent: &[u8], kind: &str, radius: f64) -> Vec<u8> {
    let mut w = Lines::new(indent);
    w.line(0, "{");
    w.pair(1, keys::TYPE, &quoted(kind));
    w.pair(1, keys::INNER_RADIUS, &coord(radius));
    w.line(0, "}");
    w.separator();
    w.into_bytes()
}

/// A system's `flags` block, each flag dated `date`.
pub fn flags_block(indent: &[u8], flags: &[String], date: &str) -> Vec<u8> {
    let mut w = Lines::new(indent);
    w.flags(0, flags, date);
    w.into_bytes()
}

pub fn deposit_entry(indent: &[u8], d: &DepositEntry<'_>) -> Vec<u8> {
    let mut w = Lines::new(indent);
    w.open(0, &d.id.to_string());
    w.pair(1, keys::TYPE, &quoted(d.kind));
    w.open(1, keys::DEPOSIT_HOLDER);
    w.pair(2, keys::TYPE, d.holder_type);
    w.pair(2, keys::ID, &d.holder.to_string());
    w.close(1);
    w.close(0);
    w.into_bytes()
}

/// An `orbital_line` entry: a line at `orbit` about the system's centre, or about planet
/// `moon_of`, which stands at `at` in system `origin`.
#[derive(Debug, Clone, PartialEq)]
pub struct OrbitalLineEntry {
    pub id: u32,
    pub orbit: f64,
    /// The planet it is drawn about; `None` about the centre, written as the null id.
    pub moon_of: Option<u32>,
    /// The coordinate's `x` and `y`: the planet's point, or 0, 0 about the centre.
    pub at: (f64, f64),
    /// The coordinate's `origin`: the planet's system, or `None` for the null id.
    pub origin: Option<u32>,
    /// Whether the coordinate ends `randomized=no`, as 3.x and 4.6 saves write it.
    pub randomized: bool,
}

pub fn orbital_line_entry(indent: &[u8], line: &OrbitalLineEntry) -> Vec<u8> {
    let id = |id: Option<u32>| id.unwrap_or(crate::NULL_ID).to_string();
    let (moon_of, (x, y), origin) = (id(line.moon_of), line.at, id(line.origin));
    let mut w = Lines::new(indent);
    w.open(0, &line.id.to_string());
    w.pair(1, keys::ORBIT, &coord(line.orbit));
    w.pair(1, keys::MOON_OF, &moon_of);
    w.open(1, keys::COORDINATE);
    w.pair(2, keys::X, &coord(x));
    w.pair(2, keys::Y, &coord(y));
    w.pair(2, keys::ORIGIN, &origin);
    if line.randomized {
        w.pair(2, keys::RANDOMIZED, "no");
    }
    w.close(1);
    w.close(0);
    w.into_bytes()
}

/// A nebula cloud's entry in the top-level `ambient_object` table.
#[derive(Debug, Clone, PartialEq)]
pub struct AmbientEntry<'a> {
    pub id: u32,
    pub kind: &'a str,
    pub system: u32,
    /// The star's position in the system.
    pub star: (f64, f64),
    /// Where the object stands beside the star.
    pub at: (f64, f64),
}

pub fn ambient_entry(indent: &[u8], a: &AmbientEntry<'_>) -> Vec<u8> {
    let mut w = Lines::new(indent);
    let null = |w: &mut Lines, key: &str| {
        w.open(2, key);
        w.pair(3, keys::TYPE, "10");
        w.pair(3, keys::ID, &crate::NULL_ID.to_string());
        w.close(2);
    };
    w.open(0, &a.id.to_string());
    w.coordinate(1, a.star, a.system, None);
    w.pair(1, keys::DATA, &quoted(a.kind));
    w.open(1, keys::PROPERTIES);
    w.coordinate(2, a.at, a.system, None);
    null(&mut w, keys::ATTACH);
    w.open(2, keys::OFFSET);
    w.line(3, "0 0 0 ");
    w.close(2);
    w.pair(2, keys::SCALE, "1");
    null(&mut w, keys::ENTITY_FACE_OBJECT);
    w.pair(2, keys::APPEAR_STATE, "\"\"");
    w.close(1);
    w.close(0);
    w.into_bytes()
}

/// A system's `ambient_object` list, for a system that has none.
pub fn ambient_list(indent: &[u8], ids: &[u32]) -> Vec<u8> {
    let mut w = Lines::new(indent);
    w.list(0, keys::AMBIENT_OBJECT, ids);
    w.into_bytes()
}

/// One end of a new wormhole pair: its entry in the top-level `natural_wormholes` table and
/// its bypass's in `bypasses`. The game fills in the rest of both on load.
#[derive(Debug, Clone, PartialEq)]
pub struct WormholeEnd {
    /// The `natural_wormholes` id.
    pub id: u32,
    pub bypass: u32,
    /// The other end's bypass.
    pub linked_to: u32,
    pub system: u32,
    /// Relative to the system's centre.
    pub at: (f64, f64),
}

/// `owner.type` of a bypass whose owner is a `natural_wormholes` row.
pub(crate) const NATURAL_WORMHOLE_OWNER: &str = "7";

pub fn natural_wormhole_entry(indent: &[u8], end: &WormholeEnd) -> Vec<u8> {
    let mut w = Lines::new(indent);
    w.open(0, &end.id.to_string());
    w.coordinate(1, end.at, end.system, None);
    w.pair(1, keys::BYPASS, &end.bypass.to_string());
    w.close(0);
    w.into_bytes()
}

/// `end`'s `bypasses` entry, whose owner is of type `owner_type`.
pub fn wormhole_bypass_entry(indent: &[u8], end: &WormholeEnd, owner_type: &str) -> Vec<u8> {
    let mut w = Lines::new(indent);
    w.open(0, &end.bypass.to_string());
    w.pair(1, keys::TYPE, &quoted("wormhole"));
    w.pair(1, keys::ACTIVE, "yes");
    w.pair(1, keys::LINKED_TO, &end.linked_to.to_string());
    w.open(1, keys::OWNER);
    w.pair(2, keys::TYPE, owner_type);
    w.pair(2, keys::ID, &end.id.to_string());
    w.close(1);
    w.close(0);
    w.into_bytes()
}

/// An item of a `timed_modifier` block.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimedItem<'a> {
    pub modifier: &'a str,
    /// `-1` for one that never expires.
    pub days: i32,
    pub multiplier: Option<f64>,
}

impl<'a> TimedItem<'a> {
    pub fn new(modifier: &'a str, days: i32) -> Self {
        Self {
            modifier,
            days,
            multiplier: None,
        }
    }
}

/// The timed items of `modifiers`, one for each of a modifier's days, and their planet features.
pub(crate) fn items_and_features(modifiers: &[NewModifier]) -> (Vec<TimedItem<'_>>, Vec<&str>) {
    let items = modifiers.iter().flat_map(|m| {
        m.days.iter().map(|&days| TimedItem {
            modifier: &m.modifier,
            days,
            multiplier: m.multiplier,
        })
    });
    let features = modifiers.iter().filter_map(|m| m.feature.as_deref());
    (items.collect(), features.collect())
}

/// A `timed_modifier` block of `items`, for an entity that has none.
pub fn timed_modifiers(indent: &[u8], items: &[TimedItem<'_>]) -> Vec<u8> {
    let mut w = Lines::new(indent);
    w.timed_modifiers(0, items);
    w.into_bytes()
}

/// `item` as an entry of `timed_modifier.items`, with the separator line after it.
pub fn timed_modifier_item(indent: &[u8], item: TimedItem<'_>) -> Vec<u8> {
    let mut w = Lines::new(indent);
    w.timed_modifier(0, item);
    w.into_bytes()
}

/// The system entry's own blocks, beside the lines every emitter writes.
impl Lines {
    fn planets(&mut self, depth: usize, planets: &[u32]) {
        for planet in planets {
            self.pair(depth, keys::PLANET, &planet.to_string());
        }
    }

    fn belts(&mut self, depth: usize, belts: &[(&str, f64)]) {
        self.open(depth, keys::ASTEROID_BELTS);
        self.line(depth + 1, "");
        for &(kind, radius) in belts {
            self.line(depth + 1, "{");
            self.pair(depth + 2, keys::TYPE, &quoted(kind));
            self.pair(depth + 2, keys::INNER_RADIUS, &coord(radius));
            self.line(depth + 1, "}");
            self.separator();
        }
        self.close(depth);
    }

    fn flags(&mut self, depth: usize, flags: &[String], date: &str) {
        self.open(depth, keys::FLAGS);
        for flag in flags {
            self.pair(depth + 1, flag, date);
        }
        self.close(depth);
    }

    /// A name's braces at `depth`, with its key, `literal` and variables inside.
    pub(crate) fn name(&mut self, depth: usize, name: &NameTemplate) {
        self.line(depth, "{");
        self.pair(depth + 1, keys::KEY, &quoted(&name.key));
        if name.literal {
            self.pair(depth + 1, keys::LITERAL, "yes");
        }
        if !name.variables.is_empty() {
            self.open(depth + 1, keys::VARIABLES);
            self.line(depth + 2, "");
            for variable in &name.variables {
                self.line(depth + 2, "{");
                self.pair(depth + 3, keys::KEY, &quoted(&variable.name));
                self.line(depth + 3, &format!("{}=", keys::VALUE));
                self.name(depth + 3, &variable.value);
                self.line(depth + 2, "}");
                self.separator();
            }
            self.close(depth + 1);
        }
        self.close(depth);
    }

    /// `coordinate={ x y origin }` at `depth`, with a `visual_height` when given one.
    pub(crate) fn coordinate(
        &mut self,
        depth: usize,
        (x, y): (f64, f64),
        origin: u32,
        height: Option<f64>,
    ) {
        self.open(depth, keys::COORDINATE);
        self.pair(depth + 1, keys::X, &coord(x));
        self.pair(depth + 1, keys::Y, &coord(y));
        self.pair(depth + 1, keys::ORIGIN, &origin.to_string());
        if let Some(height) = height {
            self.pair(depth + 1, keys::VISUAL_HEIGHT, &coord(height));
        }
        self.close(depth);
    }

    fn timed_modifiers(&mut self, depth: usize, items: &[TimedItem<'_>]) {
        self.open(depth, keys::TIMED_MODIFIER);
        self.open(depth + 1, keys::ITEMS);
        self.line(depth + 2, "");
        for &item in items {
            self.timed_modifier(depth + 2, item);
        }
        self.close(depth + 1);
        self.close(depth);
    }

    fn timed_modifier(&mut self, depth: usize, item: TimedItem<'_>) {
        self.line(depth, "{");
        if let Some(multiplier) = item.multiplier {
            self.pair(depth + 1, keys::MULTIPLIER, &coord(multiplier));
        }
        self.pair(depth + 1, keys::MODIFIER, &quoted(item.modifier));
        self.pair(depth + 1, keys::DAYS, &item.days.to_string());
        self.line(depth, "}");
        self.separator();
    }
}
