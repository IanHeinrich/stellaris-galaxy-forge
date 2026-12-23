//! Whether a save is written in a shape the editor doesn't know, as one from a game update that
//! renamed or moved something would be. An edit to such a save may miss what it should change,
//! so the player is told. Nothing is refused over it.
//!
//! Two signs count: links that disagree in numbers no save the game wrote has shown, and a key
//! the editor reads that no entry of a table has. The second is for what no link shows, such as
//! the lanes and the star class of a system.

use std::ops::Range;

use crate::document::scan_inner;
use crate::keys;
use crate::scan::{self, Entity, Index, Value};

use super::{Issue, Severity};

/// How many links may disagree in a save the game wrote. The newest saves of 156 campaigns,
/// 3.4 to 4.6 and 58 of them with mods, had three at most, while a renamed key broke hundreds.
const DISAGREEING_LINKS: usize = 25;

/// How many live entries a table needs before a key that none of them has says anything.
const ENOUGH_ENTRIES: usize = 20;

/// A table of a save and the keys the editor reads from it, each of which some entry has in
/// every one of those saves. What a galaxy may do without, such as mining stations, is left
/// out. A dot steps into a block.
struct Expected {
    section: &'static str,
    /// The table inside `section` that holds the entries, as `planets` holds `planet`.
    inner: Option<&'static str>,
    /// Whether every save has the table, be it empty as the sectors are in a game that starts
    /// with nobody but a nomad: `colony` came with 4.0.
    always: bool,
    keys: &'static [&'static str],
}

const EXPECTED: &[Expected] = &[
    Expected {
        section: keys::GALACTIC_OBJECT,
        inner: None,
        always: true,
        keys: &[
            "coordinate.x",
            "coordinate.y",
            "name.key",
            "planet",
            "star_class",
            "hyperlane",
            "starbases",
            "fleet_presence",
            "inner_radius",
            "outer_radius",
        ],
    },
    Expected {
        section: keys::PLANETS,
        inner: Some(keys::PLANET),
        always: true,
        keys: &[
            "name.key",
            "planet_class",
            "planet_size",
            "coordinate.x",
            "coordinate.origin",
            "orbit",
            "entity",
            "moon_of",
            "moons",
            "deposits",
        ],
    },
    Expected {
        section: keys::DEPOSIT,
        inner: None,
        always: true,
        keys: &["type"],
    },
    Expected {
        section: keys::FLEET,
        inner: None,
        always: true,
        keys: &[
            "name.key",
            "ships",
            "movement_manager.coordinate.origin",
            "movement_manager.state",
        ],
    },
    Expected {
        section: keys::SHIPS,
        inner: None,
        always: true,
        keys: &["name.key", "fleet", "coordinate.origin"],
    },
    Expected {
        section: keys::STARBASE_MGR,
        inner: Some(keys::STARBASES),
        always: true,
        keys: &["station", "level"],
    },
    Expected {
        section: keys::COLONY,
        inner: None,
        always: false,
        keys: &["carrier.type", "carrier.reference"],
    },
    Expected {
        section: keys::COUNTRY,
        inner: None,
        always: true,
        keys: &[
            "name.key",
            "type",
            "flag.icon",
            "flag.colors",
            "government.type",
            "ethos",
            "owned_planets",
            "fleets_manager.owned_fleets",
            "modules.standard_economy_module.resources",
        ],
    },
    Expected {
        section: keys::LEADERS,
        inner: None,
        always: true,
        keys: &["name", "species", "class", "level", "country"],
    },
    Expected {
        section: keys::SECTORS,
        inner: None,
        always: true,
        keys: &["systems", "owner"],
    },
    Expected {
        section: keys::SPECIES_DB,
        inner: None,
        always: true,
        keys: &["name", "class", "portrait", "traits"],
    },
];

/// What of the save `src`, indexed as `index`, is in a shape the editor doesn't know, a line
/// each for the log; none for a save it knows. `links` is what [`super::references::check`]
/// found in it, or why it could not be read.
pub(crate) fn unfamiliar(
    src: &[u8],
    index: &Index,
    links: Result<&[Issue], String>,
) -> Vec<String> {
    let mut lines = Vec::new();
    match links {
        Err(reason) => lines.push(format!("the links could not be read: {reason}")),
        Ok(links) => {
            let mut disagree = links.iter().filter(|link| link.severity != Severity::Info);
            let count = disagree.clone().count();
            if count > DISAGREEING_LINKS
                && let Some(first) = disagree.next()
            {
                lines.push(format!(
                    "{count} links disagree, the first: {}",
                    first.message
                ));
            }
        }
    }
    for table in EXPECTED {
        lines.extend(missing(src, index, table));
    }
    lines
}

/// The keys of `table` that none of its entries has, or that the table itself is missing.
fn missing(src: &[u8], index: &Index, table: &Expected) -> Vec<String> {
    let scanned;
    let (entries, name, there): (&[Entity], String, bool) = match table.inner {
        None => (
            index.entities(table.section),
            table.section.to_owned(),
            index.section(table.section).is_some(),
        ),
        Some(inner) => {
            scanned = scan_inner(index, src, table.section).ok().flatten();
            let scanned = scanned.as_ref();
            (
                scanned.map_or(&[][..], |i| i.entities(inner)),
                format!("{}.{inner}", table.section),
                scanned.is_some_and(|i| i.section(inner).is_some()),
            )
        }
    };
    if table.always && !there {
        return vec![format!("no {name}")];
    }
    let live = || {
        entries.iter().filter_map(|entity| match entity.value {
            Value::Block { open, close } => Some(open + 1..close),
            Value::Scalar(_) => None,
        })
    };
    if live().take(ENOUGH_ENTRIES).count() < ENOUGH_ENTRIES {
        return Vec::new();
    }
    let mut unseen = table.keys.to_vec();
    for entry in live() {
        unseen.retain(|path| !has(src, entry.clone(), path));
        if unseen.is_empty() {
            break;
        }
    }
    unseen
        .iter()
        .map(|key| format!("no {name} has {key}"))
        .collect()
}

/// Whether the statements in `range` hold the key at `path`.
fn has(src: &[u8], range: Range<usize>, path: &str) -> bool {
    let Ok(index) = scan::scan_range(src, range) else {
        return false;
    };
    let (key, rest) = path
        .split_once('.')
        .map_or((path, None), |(key, rest)| (key, Some(rest)));
    index.sections_named(key).any(|section| match rest {
        None => true,
        Some(rest) => match section.value {
            Value::Block { open, close } => has(src, open + 1..close, rest),
            Value::Scalar(_) => false,
        },
    })
}
