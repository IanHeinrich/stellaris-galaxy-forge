//! What is worked out once for a save from the bytes it was opened with: which rows of its tables
//! can't be read, and the shapes its version writes.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use crate::Span;
use crate::cst;
use crate::document::Document;
use crate::keys;
use crate::overlay::Anchor;
use crate::projections::galaxy::ProjectionError;
use crate::scan::{self, Entity};
use crate::validate::links::{self, Table, Tables};

/// Filled a piece at a time, each on first use.
#[derive(Debug)]
pub(crate) struct Loaded {
    unread: BTreeMap<Table, OnceLock<Result<Vec<Entity>, ProjectionError>>>,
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
    /// op wrote can always be, so only the ones `doc` was opened with are looked at. The error is a
    /// table whose rows can't be told apart, or one that is missing some.
    pub(crate) fn unread_in(
        &self,
        doc: &Document,
        table: Table,
    ) -> Result<Vec<u32>, ProjectionError> {
        let Some(unread) = self.unread.get(&table) else {
            return Ok(Vec::new());
        };
        let unread = unread.get_or_init(|| {
            let rows = match table.loaded(doc)? {
                Some((index, key)) => match index.stray(key) {
                    Some(stray) => {
                        return Err(ProjectionError::SectionField {
                            section: table.section(),
                            reason: stray.to_string(),
                        });
                    }
                    None => index.entities(key).iter(),
                },
                None => [].iter(),
            };
            let unread = rows.filter(|row| !cst::reads(row.stmt.slice(doc.original())));
            Ok(unread.copied().collect())
        });
        Ok(ids(doc, unread.as_ref().map_err(Clone::clone)?))
    }

    /// [`Self::unread_in`]; none for a table whose rows can't be told apart.
    pub(crate) fn unread_rows(&self, doc: &Document, table: Table) -> Vec<u32> {
        self.unread_in(doc, table).unwrap_or_default()
    }

    /// What is wrong with `table` as far as something has looked through it, as
    /// [`Self::unread_in`] says; `None` while nothing has.
    pub(crate) fn found_in(
        &self,
        doc: &Document,
        table: Table,
    ) -> Option<Result<Vec<u32>, &ProjectionError>> {
        let found = self.unread.get(&table)?.get()?;
        Some(found.as_ref().map(|rows| ids(doc, rows)))
    }

    /// The sections that hold no table and can't be read, by key, once something has asked for
    /// one of them.
    pub(crate) fn found_sections(&self) -> &[(String, Span)] {
        self.unread_sections.get().map_or(&[], Vec::as_slice)
    }

    /// Whether something has looked through `table`.
    pub(crate) fn has_read(&self, table: Table) -> bool {
        (self.unread.get(&table)).is_some_and(|found| found.get().is_some())
    }

    /// Whether something has asked for the sections that hold no table.
    pub(crate) fn has_read_sections(&self) -> bool {
        self.unread_sections.get().is_some()
    }

    /// The first section that holds no table, can name a row of one of `kinds` and can't be read
    /// as it stands now. Each nebula is a section of its own, and the galaxy lists it.
    pub(crate) fn unread_section(&self, doc: &Document, kinds: Tables) -> Option<&str> {
        let unread = self.unread_sections.get_or_init(|| {
            let src = doc.original();
            (doc.index().sections().iter())
                .map(|section| (scan::key_name(src, section), section.stmt))
                .filter(|(key, _)| key != keys::NEBULA && links::section_names(key, Tables::ALL))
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

/// The ids of those of `rows` that can't be read as they stand now.
fn ids(doc: &Document, rows: &[Entity]) -> Vec<u32> {
    let unread = rows.iter().filter(|row| !reads_now(doc, row));
    unread
        .filter_map(|row| u32::try_from(row.id).ok())
        .collect()
}

/// The rows of `table` that `doc` was opened with, none when it has no such table.
pub(crate) fn loaded_rows(doc: &Document, table: Table) -> Result<&[Entity], ProjectionError> {
    let loaded = table.loaded(doc)?;
    Ok(loaded.map_or(&[], |(index, key)| index.entities(key)))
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
