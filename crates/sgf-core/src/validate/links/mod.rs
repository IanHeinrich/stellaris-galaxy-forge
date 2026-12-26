//! What names what: every place in a save that holds the id of a row of another table, the
//! table the id belongs to, and what an edit that takes the row out does with the place.
//!
//! The table holds the writers to their word and doesn't drive them. The reference rules take
//! each link's key and table from it, `sgf links` lists a save by it, and the tests search what
//! each edit wrote for ids that went. It lists far more than the editor reads, so it stands apart
//! from [`crate::keys::paths`], which says which versions write a key.

mod bodies;
mod colonies;
mod empires;
mod events;
mod fleets;
mod read;
mod systems;
mod tables;

use std::sync::LazyLock;

pub use read::{Error, Link, Save, Statement};
pub use tables::{Table, Tables};

/// A place that holds ids. In `path`, `/` steps into a block, `#` is any id, `[]` a block without
/// a key and `..` any blocks or none. The value there is one id, or a block that lists them.
#[derive(Debug)]
pub struct Place {
    pub path: &'static str,
    pub names: Names,
    pub after: After,
}

/// Which table the ids at a place belong to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Names {
    /// Every id is one table's.
    One(Table),
    /// The `type` beside the id says which. A type that isn't listed names nothing.
    ByType(&'static [(&'static str, Table)]),
    /// The key is the id, and its value something else.
    Key(Table),
}

/// What an edit that takes a row out does with a place that names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum After {
    /// No edit leaves the id there.
    Taken,
    /// Some edit leaves it, and the game was seen to clean it up or play on, as the reason says.
    Left(&'static str),
    /// Some edit leaves it, and what the game makes of it is not known.
    Unknown,
}

impl After {
    pub fn word(self) -> &'static str {
        match self {
            Self::Taken => "taken",
            Self::Left(_) => "left",
            Self::Unknown => "unknown",
        }
    }
}

// What was seen of the places an edit leaves.
const GAMES_OWN: &str = "the game's own saves name gone rows here (4.6.2)";
const KEPT: &str = "the game keeps it, and played on for a month or a year without harm (4.6.2)";
const ON_LOAD: &str = "the game drops it on load (4.6.2)";
const WITHIN_A_MONTH: &str = "the game drops it within a month (4.6.2)";
const WITHIN_A_DAY: &str = "the game drops the sector within a day (4.6.2)";

const PLACES: [&[Place]; 6] = [
    systems::PLACES,
    bodies::PLACES,
    colonies::PLACES,
    fleets::PLACES,
    empires::PLACES,
    events::PLACES,
];

pub fn places() -> impl Iterator<Item = &'static Place> {
    PLACES.into_iter().flatten()
}

/// Where a place that can name rows of `kinds` stands: in the rows of a table, or in a section that
/// is no table.
struct Holder {
    table: Option<Table>,
    section: &'static str,
    kinds: Tables,
}

static HOLDERS: LazyLock<Vec<Holder>> = LazyLock::new(|| {
    places()
        .map(|place| Holder {
            table: place.table(),
            section: place.path.split('/').next().unwrap_or(place.path),
            kinds: place.kinds(),
        })
        .collect()
});

/// The tables a row of which can name a row of one of `kinds`.
pub(crate) fn tables_naming(kinds: Tables) -> Tables {
    HOLDERS
        .iter()
        .filter(|holder| kinds.iter().any(|kind| holder.kinds.has(kind)))
        .filter_map(|holder| holder.table)
        .fold(Tables::default(), |all, table| {
            all.and(Tables::of(&[table]))
        })
}

/// Whether section `key`, in what it holds outside the tables, can name a row of one of `kinds`.
pub(crate) fn section_names(key: &str, kinds: Tables) -> bool {
    HOLDERS
        .iter()
        .filter(|holder| holder.table.is_none() && holder.section == key)
        .any(|holder| kinds.iter().any(|kind| holder.kinds.has(kind)))
}

const fn one(path: &'static str, table: Table, after: After) -> Place {
    Place {
        path,
        names: Names::One(table),
        after,
    }
}

const fn by_type(
    path: &'static str,
    types: &'static [(&'static str, Table)],
    after: After,
) -> Place {
    Place {
        path,
        names: Names::ByType(types),
        after,
    }
}

const fn key(path: &'static str, table: Table, after: After) -> Place {
    Place {
        path,
        names: Names::Key(table),
        after,
    }
}

/// The place at `path`. A path the table lacks fails to compile where the result is a `const`.
pub(super) const fn place(path: &str) -> &'static Place {
    let mut group = 0;
    while group < PLACES.len() {
        let mut row = 0;
        while row < PLACES[group].len() {
            if same(PLACES[group][row].path.as_bytes(), path.as_bytes()) {
                return &PLACES[group][row];
            }
            row += 1;
        }
        group += 1;
    }
    panic!("no such place in the table of links")
}

const fn same(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut at = 0;
    while at < a.len() {
        if a[at] != b[at] {
            return false;
        }
        at += 1;
    }
    true
}

impl Place {
    pub(super) fn can_name(&self, table: Table) -> bool {
        match self.names {
            Names::One(named) | Names::Key(named) => named == table,
            Names::ByType(types) => types.iter().any(|&(_, named)| named == table),
        }
    }

    fn kinds(&self) -> Tables {
        match self.names {
            Names::One(named) | Names::Key(named) => Tables::of(&[named]),
            Names::ByType(types) => types.iter().fold(Tables::default(), |all, &(_, named)| {
                all.and(Tables::of(&[named]))
            }),
        }
    }

    /// The table whose rows hold it.
    fn table(&self) -> Option<Table> {
        Table::all().find(|table| {
            let rest = self.path.strip_prefix(table.path());
            rest.is_some_and(|rest| rest.starts_with('/'))
        })
    }

    /// The key inside its row, as a finding words it: `movement_manager.coordinate.origin`.
    pub(super) fn key(&self) -> String {
        let mut steps: Vec<&str> = self.path.split('/').collect();
        let row = steps.iter().position(|step| ["#", "[]"].contains(step));
        steps.drain(..=row.unwrap_or(0));
        let end = steps.iter().position(|step| *step == "[]");
        steps.truncate(end.unwrap_or(steps.len()));
        steps.join(".")
    }
}
