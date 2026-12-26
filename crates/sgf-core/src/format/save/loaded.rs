//! What is worked out once for a save from the bytes it was opened with: which rows of its tables
//! can't be read, and the shapes its version writes.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use crate::Span;
use crate::cst;
use crate::document::Document;
use crate::overlay::Anchor;
use crate::projections::galaxy::ProjectionError;
use crate::scan::{self, Entity};
use crate::validate::links::{self, Table, Tables};

/// Filled a piece at a time, each on first use.
#[derive(Debug)]
pub(crate) struct Loaded {
    unread: BTreeMap<Table, OnceLock<Vec<Entity>>>,
    unread_sections: OnceLock<Vec<(String, Span)>>,
    pub(super) shapes: Shapes,
}

/// The answers of [`super::version`] that take a look through a table.
#[derive(Debug, Default)]
pub(super) struct Shapes {
    pub fleet_kind_block: OnceLock<&'static str>,
    pub planet_megastructures: OnceLock<bool>,
    pub background_stratum: OnceLock<bool>,
    pub required_components: OnceLock<bool>,
    pub randomized: OnceLock<bool>,
    pub binary_flags: OnceLock<bool>,
}

impl Default for Loaded {
    fn default() -> Self {
        Self {
            unread: Table::all().map(|table| (table, OnceLock::new())).collect(),
            unread_sections: OnceLock::new(),
            shapes: Shapes::default(),
        }
    }
}

impl Loaded {
    /// The ids of the rows of `table` that can't be read as they stand now, in file order. A row an
    /// op wrote can always be, so only the ones `doc` was opened with are looked at.
    pub(crate) fn unread_rows(&self, doc: &Document, table: Table) -> Vec<u32> {
        let Some(unread) = self.unread.get(&table) else {
            return Vec::new();
        };
        let unread = unread.get_or_init(|| {
            let rows = loaded_rows(doc, table).unwrap_or_default().iter();
            rows.filter(|row| !cst::reads(row.stmt.slice(doc.original())))
                .copied()
                .collect()
        });
        let rows = unread.iter().filter(|row| !reads_now(doc, row));
        rows.filter_map(|row| u32::try_from(row.id).ok()).collect()
    }

    /// The first section that holds no table, can name a row of one of `kinds` and can't be read
    /// as it stands now.
    pub(crate) fn unread_section(&self, doc: &Document, kinds: Tables) -> Option<&str> {
        let unread = self.unread_sections.get_or_init(|| {
            let src = doc.original();
            (doc.index().sections().iter())
                .map(|section| (scan::key_name(src, section), section.stmt))
                .filter(|(key, _)| links::section_names(key, Tables::ALL))
                .filter(|(_, stmt)| !cst::reads(stmt.slice(src)))
                .map(|(key, stmt)| (key.into_owned(), stmt))
                .collect()
        });
        let reads = |stmt| doc.current(Anchor::Original(stmt)).map_or(true, cst::reads);
        (unread.iter())
            .find(|(key, stmt)| links::section_names(key, kinds) && !reads(*stmt))
            .map(|(key, _)| key.as_str())
    }
}

/// The rows of `table` that `doc` was opened with, none when it has no such table.
pub(crate) fn loaded_rows(doc: &Document, table: Table) -> Result<&[Entity], ProjectionError> {
    Ok(match table.inner() {
        None => doc.index().entities(table.section()),
        Some((above, key)) => match doc.inner_index(above)? {
            Some(index) => index.entities(key),
            None => &[],
        },
    })
}

/// Whether row `id` of `table` can be read as it stands now. One the table doesn't hold can't be
/// said to be unreadable.
pub(crate) fn reads_row(doc: &Document, table: Table, id: u32) -> bool {
    let rows = loaded_rows(doc, table).unwrap_or_default();
    let row = rows.iter().find(|row| row.id == u64::from(id));
    row.is_none_or(|row| reads_now(doc, row))
}

fn reads_now(doc: &Document, row: &Entity) -> bool {
    let current = doc.current(Anchor::Original(row.stmt));
    current.map_or(true, cst::reads)
}
