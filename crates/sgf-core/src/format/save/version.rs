//! The game version a save names, and the shapes the game's versions write differently. A shape is
//! read from the save's own rows, and only one they don't show goes by the version.

use crate::archive;
use crate::document::Document;
use crate::keys;
use crate::ops::OpError;
use crate::projections::galaxy::ProjectionError;
use crate::scan::{self, Entity, Value};

/// The first major version whose saves take the ops that write whole entries.
pub const WHOLE_ENTRIES_FROM_MAJOR: u32 = 4;

/// The first major and minor version whose game removes a system whole, and so loads a save
/// with one removed.
const DELETE_SYSTEMS_FROM: (u32, u32) = (4, 6);

/// The major and minor version a save was written by. One that can't be read counts as the
/// newest, since a new game version is what changes how it is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SaveVersion(Option<(u32, u32)>);

impl SaveVersion {
    /// The version `meta` names, or else the one the gamestate does.
    pub(crate) fn of(doc: &Document) -> Self {
        let named = || {
            let version = doc.index().section(keys::meta::VERSION)?;
            let Value::Scalar(text) = version.value else {
                return None;
            };
            let text = std::str::from_utf8(scan::unquote(text.slice(doc.original()))).ok()?;
            Self::read(text)
        };
        Self(Self::read(&version(doc)).or_else(named))
    }

    fn read(text: &str) -> Option<(u32, u32)> {
        let mut numbers = version_numbers(text);
        Some((numbers.next()?, numbers.next().unwrap_or(0)))
    }

    /// The major and minor version, or `None` for one that can't be read.
    pub(crate) fn numbers(self) -> Option<(u32, u32)> {
        self.0
    }

    /// Whether the save is of `version` or a later one.
    pub(crate) fn at_least(self, version: (u32, u32)) -> bool {
        self.0.is_none_or(|own| own >= version)
    }
}

/// The version `meta` names, `Cygnus v4.5.0`; empty when it can't be read.
pub(crate) fn version(doc: &Document) -> String {
    archive::parse_meta(doc.meta())
        .map(|meta| meta.version)
        .unwrap_or_default()
}

/// The numbers of the first version in `text`: 4, 5 and 0 of `Cygnus v4.5.0`, `4.5.0-beta` or
/// `v4.5.0 (beta)`. A number with no dot in it counts only when `text` holds no other.
pub(crate) fn version_numbers(text: &str) -> impl Iterator<Item = u32> {
    let runs = || {
        text.split(|c: char| !c.is_ascii_digit() && c != '.')
            .map(|run| run.trim_matches('.'))
            .filter(|run| !run.is_empty())
    };
    let version = runs()
        .find(|run| run.contains('.'))
        .or_else(|| runs().next());
    version
        .unwrap_or_default()
        .split('.')
        .map_while(|number| number.parse().ok())
}

/// Only a 4.x save takes the ops that write whole entries: a 3.x system carries an `arm`
/// and more that nothing here writes.
pub(crate) fn check_version(doc: &Document) -> Result<(), OpError> {
    match SaveVersion::of(doc).at_least((WHOLE_ENTRIES_FROM_MAJOR, 0)) {
        true => Ok(()),
        false => Err(OpError::VersionTooOld(version(doc))),
    }
}

/// Whether the readers know how the save writes its colonies, which bodies are moons or have
/// rings, and which fleets are military. A 3.x save writes each of them another way.
pub(crate) fn shows_colonies(doc: &Document) -> bool {
    SaveVersion::of(doc).at_least((4, 0))
}

/// Only a save of [`DELETE_SYSTEMS_FROM`] or later takes [`crate::ops::Op::DeleteSystem`] of a
/// system it held when it was opened.
pub(crate) fn check_delete_systems(doc: &Document) -> Result<(), OpError> {
    match SaveVersion::of(doc).at_least(DELETE_SYSTEMS_FROM) {
        true => Ok(()),
        false => Err(OpError::VersionBefore {
            needed: DELETE_SYSTEMS_FROM,
            version: version(doc),
        }),
    }
}

/// Whether a planet lists its rows in `megastructures`, as one of 4.6 with any does.
pub(crate) fn lists_planet_megastructures(doc: &Document) -> bool {
    let planets = || doc.inner_index(keys::PLANETS).ok().flatten();
    *(doc.loaded().shapes.planet_megastructures).get_or_init(|| {
        SaveVersion::of(doc).at_least((4, 6))
            || planets().is_some_and(|index| {
                any_writes(doc, index.entities(keys::PLANET), keys::MEGASTRUCTURES)
            })
    })
}

/// Whether a leader writes its `background_stratum`, as some of 4.6 do.
pub(crate) fn writes_background_stratum(doc: &Document) -> bool {
    let leaders = || doc.index().entities(keys::LEADERS);
    *(doc.loaded().shapes.background_stratum).get_or_init(|| {
        SaveVersion::of(doc).at_least((4, 6))
            || any_writes(doc, leaders(), keys::BACKGROUND_STRATUM)
    })
}

/// Whether a starbase writes its `design_required_components`, as most of 4.6 do.
pub(crate) fn writes_required_components(doc: &Document) -> bool {
    let manager = || doc.inner_index(keys::STARBASE_MGR).ok().flatten();
    *(doc.loaded().shapes.required_components).get_or_init(|| {
        SaveVersion::of(doc).at_least((4, 6))
            || manager().is_some_and(|index| {
                let starbases = index.entities(keys::STARBASES);
                any_writes(doc, starbases, keys::DESIGN_REQUIRED_COMPONENTS)
            })
    })
}

/// The block of a fleet that says it is a station: `properties` from 4.5, `settings` before. A
/// fleet of 4.5 can have a `settings` as well, which holds something else.
pub(crate) fn fleet_kind_block(doc: &Document) -> &'static str {
    let has = |key: &str| {
        let mut fleets = doc.index().entities(keys::FLEET).iter();
        fleets.any(|fleet| has_key(doc, fleet, key))
    };
    let newer = || match has(keys::PROPERTIES) {
        true => true,
        false => !has(keys::SETTINGS) && SaveVersion::of(doc).at_least((4, 5)),
    };
    (doc.loaded().shapes.fleet_kind_block).get_or_init(|| match newer() {
        true => keys::PROPERTIES,
        false => keys::SETTINGS,
    })
}

/// Whether the coordinate of an orbit line, a fleet or a ship ends with `randomized=no`, as in
/// 3.x and 4.6 and not in 4.4 and 4.5. Every ship and fleet of a version has it or none has.
pub(crate) fn writes_randomized(doc: &Document) -> bool {
    let coordinate = memchr::memmem::Finder::new(b"\tcoordinate=");
    let ships = doc.index().entities(keys::SHIPS).iter();
    let mut placed = ships
        .map(|ship| ship.stmt.slice(doc.original()))
        .filter(|ship| coordinate.find(ship).is_some());
    *(doc.loaded().shapes.randomized).get_or_init(|| match placed.next() {
        Some(ship) => writes(ship, keys::RANDOMIZED),
        None => {
            let version = SaveVersion::of(doc);
            !version.at_least((WHOLE_ENTRIES_FROM_MAJOR, 0)) || version.at_least((4, 6))
        }
    })
}

/// Whether the save's planets write `binary_flags`, as those of 4.x do and no 3.x planet does.
/// The day a galaxy starts, its moons and ringed planets already write it.
pub(crate) fn writes_binary_flags(doc: &Document) -> Result<bool, ProjectionError> {
    let planets = doc.inner_index(keys::PLANETS)?;
    Ok(*(doc.loaded().shapes.binary_flags).get_or_init(|| {
        SaveVersion::of(doc).at_least((WHOLE_ENTRIES_FROM_MAJOR, 0))
            || planets.is_some_and(|index| {
                any_writes(doc, index.entities(keys::PLANET), keys::BINARY_FLAGS)
            })
    }))
}

/// Whether one of `rows` has a line that starts with `key`, at any depth.
fn any_writes(doc: &Document, rows: &[Entity], key: &str) -> bool {
    let rows = rows.iter().map(|row| row.stmt.slice(doc.original()));
    let key = memchr::memmem::Finder::new(key).into_owned();
    rows.into_iter().any(|row| {
        key.find_iter(row)
            .any(|at| starts_line(row, at, key.needle()))
    })
}

fn writes(row: &[u8], key: &str) -> bool {
    memchr::memmem::find_iter(row, key).any(|at| starts_line(row, at, key.as_bytes()))
}

/// Whether the `key` at `at` in `row` is a key at the start of its line.
fn starts_line(row: &[u8], at: usize, key: &[u8]) -> bool {
    row.get(at + key.len()) == Some(&b'=')
        && row[..at]
            .last()
            .is_some_and(|before| matches!(before, b'\t' | b'\n'))
}

/// Whether `row` has `key` as a key of its own.
fn has_key(doc: &Document, row: &Entity, key: &str) -> bool {
    let Value::Block { open, close } = row.value else {
        return false;
    };
    let fields = scan::scan_range(doc.original(), open + 1..close);
    fields.is_ok_and(|fields| fields.section(key).is_some())
}
