//! The systems, planets, deposits, dig sites, wormholes, megastructures, leaders, species and
//! outposts a save gained after it was opened, each outpost with its construction queue.
//!
//! The index is scanned once, from the bytes as loaded, so an entity an op wrote is found
//! here instead: an inserted statement, or a tombstone (`<id>=none`) rewritten as a new
//! entity in its slot. Like a scenario's id map, it is read again from the bytes each slot
//! holds after every edit, undo and redo, never kept as a running tally. Two things the
//! bytes cannot say are kept beside them: the construction an added megastructure row was
//! written with, by its slot, and the [`Marks`] adds left on other things.

use std::collections::BTreeMap;

use crate::cst::Node;
use crate::document::Document;
use crate::entity::address;
use crate::entity::views::EntityKind;
use crate::format::save::alloc::{Appended, entity_id, read_appended};
use crate::format::save::entity_at;
use crate::format::save::marks::Marks;
use crate::format::save::searched;
use crate::keys;
use crate::ops::MegastructureConstruction;
use crate::overlay::{Anchor, Overlay};
use crate::projections::galaxy::{ProjectionError, Skipped};
use crate::scan::{self, Index};
use crate::validate::links;

/// The id-keyed tables an op adds entities to: an entity kind's, or the ambient objects,
/// the dig sites of `archaeological_sites.sites`, the bypasses, the orbit lines and the queues
/// of `construction.queue_mgr.queues`, which the inspector does not address.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Table {
    Entity(EntityKind),
    AmbientObject,
    DigSite,
    Bypass,
    OrbitalLine,
    ConstructionQueue,
}

impl Table {
    const ALL: [Self; 15] = [
        Self::Entity(EntityKind::System),
        Self::Entity(EntityKind::Planet),
        Self::Entity(EntityKind::Deposit),
        Self::Entity(EntityKind::Wormhole),
        Self::Entity(EntityKind::Megastructure),
        Self::Entity(EntityKind::Fleet),
        Self::Entity(EntityKind::Ship),
        Self::Entity(EntityKind::Starbase),
        Self::Entity(EntityKind::Leader),
        Self::Entity(EntityKind::Species),
        Self::AmbientObject,
        Self::DigSite,
        Self::Bypass,
        Self::OrbitalLine,
        Self::ConstructionQueue,
    ];

    /// The top-level section the table's entities stand in.
    pub(crate) fn section(self) -> &'static str {
        match self {
            Self::Entity(kind) => address(kind).section,
            Self::AmbientObject => keys::AMBIENT_OBJECT,
            Self::DigSite => keys::ARCHAEOLOGICAL_SITES,
            Self::Bypass => keys::BYPASSES,
            Self::OrbitalLine => keys::ORBITAL_LINE,
            Self::ConstructionQueue => keys::CONSTRUCTION,
        }
    }

    /// The section [`Document::index`] or [`Document::inner_index`] knows the rows by, and the
    /// key they stand under inside it when the section is only their container.
    fn path(self) -> (&'static str, Option<&'static str>) {
        match self {
            Self::Entity(kind) => {
                let address = address(kind);
                (address.section, address.inner)
            }
            Self::DigSite => (keys::ARCHAEOLOGICAL_SITES, Some(keys::SITES)),
            Self::ConstructionQueue => (keys::QUEUE_MGR, Some(keys::QUEUES)),
            Self::AmbientObject | Self::Bypass | Self::OrbitalLine => (self.section(), None),
        }
    }

    /// The index the rows the file was opened with stand in, and the key they stand under;
    /// `None` when the save has no such section.
    pub(crate) fn loaded(
        self,
        doc: &Document,
    ) -> Result<Option<(&Index, &'static str)>, ProjectionError> {
        Ok(match self.path() {
            (section, None) => Some((doc.index(), section)),
            (section, Some(key)) => doc.inner_index(section)?.map(|index| (index, key)),
        })
    }

    /// The table a top-level section holds, if it is one of these.
    fn of_section(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|table| table.section() == key)
    }
}

impl From<EntityKind> for Table {
    fn from(kind: EntityKind) -> Self {
        Self::Entity(kind)
    }
}

impl From<EntityKind> for links::Table {
    fn from(kind: EntityKind) -> Self {
        match kind {
            EntityKind::System => Self::System,
            EntityKind::Planet => Self::Planet,
            EntityKind::Colony => Self::Colony,
            EntityKind::Fleet => Self::Fleet,
            EntityKind::Ship => Self::Ship,
            EntityKind::Starbase => Self::Starbase,
            EntityKind::Megastructure => Self::Megastructure,
            EntityKind::Country => Self::Country,
            EntityKind::PopGroup => Self::PopGroup,
            EntityKind::Sector => Self::Sector,
            EntityKind::Deposit => Self::Deposit,
            EntityKind::Wormhole => Self::Wormhole,
            EntityKind::Leader => Self::Leader,
            EntityKind::Species => Self::Species,
        }
    }
}

impl From<Table> for links::Table {
    fn from(table: Table) -> Self {
        match table {
            Table::Entity(kind) => kind.into(),
            Table::AmbientObject => Self::AmbientObject,
            Table::DigSite => Self::Site,
            Table::Bypass => Self::Bypass,
            Table::OrbitalLine => Self::OrbitalLine,
            Table::ConstructionQueue => Self::Queue,
        }
    }
}

/// What the add that wrote a megastructure row gave it: its construction and the planet flags
/// it wrote on its body.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Written {
    pub construction: Option<MegastructureConstruction>,
    pub body_flags: Option<Vec<String>>,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Added {
    by_slot: BTreeMap<Anchor, (Table, u32)>,
    by_id: BTreeMap<(Table, u32), Anchor>,
    /// Keyed by the slot the row was written into. An entry outlives its row, since an undo
    /// or redo puts the same row back in the same slot, and no later row takes that slot: a
    /// megastructure is only ever appended, and an inserted slot is never reused.
    written: BTreeMap<Anchor, Written>,
    marks: Marks,
    /// Each inserted slot of a slot table holding an entry, with its id and whether it is
    /// a tombstone, so the allocator does not parse every added entry on each read.
    appended: BTreeMap<Anchor, (u32, bool)>,
}

impl Added {
    pub const fn new() -> Self {
        Self {
            by_slot: BTreeMap::new(),
            by_id: BTreeMap::new(),
            written: BTreeMap::new(),
            marks: Marks::new(),
            appended: BTreeMap::new(),
        }
    }

    /// The entries inserted at `at`, in file order.
    pub fn appended_at(&self, at: usize) -> impl Iterator<Item = Appended> + '_ {
        let slots = Anchor::Inserted { at, seq: 1 }..=Anchor::Inserted { at, seq: u32::MAX };
        self.appended
            .range(slots)
            .map(|(&anchor, &(id, dead))| Appended { anchor, id, dead })
    }

    /// What the add that wrote megastructure row `id` gave it; `None` for a row no add of
    /// this session wrote.
    pub fn written(&self, id: u32) -> Option<&Written> {
        let slot = self.get(EntityKind::Megastructure, id)?;
        self.written.get(&slot)
    }

    /// Keep what megastructure row `id`, which an op just added, was written with.
    pub fn keep_written(&mut self, id: u32, written: Written) {
        if let Some(slot) = self.get(EntityKind::Megastructure, id) {
            self.written.insert(slot, written);
        }
    }

    /// The constructions that name body `body`, each by its row's slot. A row since removed is
    /// among them, since an undo can put it back.
    pub fn constructions_on(&self, body: u32) -> impl Iterator<Item = Anchor> + '_ {
        let written = self.written.iter();
        written
            .filter(move |(_, written)| {
                (written.construction.as_ref()).is_some_and(|built| built.names(body))
            })
            .map(|(&slot, _)| slot)
    }

    pub fn marks(&self) -> &Marks {
        &self.marks
    }

    /// Make `marks` the marks, as an op, an undo or a redo leaves them.
    pub fn set_marks(&mut self, marks: Marks) {
        self.marks = marks;
    }

    /// The slot standing for entity `id` of `table`, when an op wrote it.
    pub fn get(&self, table: impl Into<Table>, id: u32) -> Option<Anchor> {
        self.by_id.get(&(table.into(), id)).copied()
    }

    /// Whether `slot` stands for an entity an op wrote, not for the one the file held there.
    pub fn holds(&self, slot: Anchor) -> bool {
        self.by_slot.contains_key(&slot)
    }

    /// Every entity of `table` an op wrote, with its slot, in emission order.
    pub fn entries(&self, table: impl Into<Table>) -> impl Iterator<Item = (u32, Anchor)> + '_ {
        let table = table.into();
        self.by_slot
            .iter()
            .filter(move |(_, (t, _))| *t == table)
            .map(|(&anchor, &(_, id))| (id, anchor))
    }

    /// Read `slots` again from the bytes they hold now: a slot emptied or put back as it
    /// was loaded names nothing, and one holding a new entity names it.
    pub fn refresh(&mut self, original: &[u8], index: &Index, overlay: &Overlay, slots: &[Anchor]) {
        for &slot in slots {
            // A renumbering moves an id from one slot to another, so the id may already
            // stand for a slot read earlier in this pass.
            if let Some(old) = self.by_slot.remove(&slot)
                && self.by_id.get(&old) == Some(&slot)
            {
                self.by_id.remove(&old);
            }
            self.appended.remove(&slot);
            let Some(table) = table_at(original, index, slot.start()) else {
                continue;
            };
            let Ok(bytes) = overlay.current(slot, original) else {
                continue;
            };
            if slot.is_inserted()
                && let Some(entry) = read_appended(bytes)
            {
                self.appended.insert(slot, entry);
            }
            // A system is only ever inserted: none is written over another's slot. So is a
            // queue, and what else stands in `construction` is an item.
            let inserted = [Table::Entity(EntityKind::System), Table::ConstructionQueue];
            if inserted.contains(&table) && !slot.is_inserted() {
                continue;
            }
            let Some(id) = entity_id(bytes) else {
                continue;
            };
            if let Anchor::Original(span) = slot
                && entity_id(span.slice(original)) == Some(id)
            {
                continue;
            }
            self.by_slot.insert(slot, (table, id));
            self.by_id.insert((table, id), slot);
        }
    }
}

/// The table whose top-level section holds offset `at`.
fn table_at(original: &[u8], index: &Index, at: usize) -> Option<Table> {
    let sections = index.sections();
    let i = sections.partition_point(|s| s.stmt.end <= at);
    let section = sections.get(i).filter(|s| s.stmt.start <= at)?;
    Table::of_section(&scan::key_name(original, section))
}

/// One row of a keyed table as the bytes now standing for it hold it.
pub(crate) struct Row<'d> {
    pub(crate) id: u32,
    pub(crate) anchor: Anchor,
    pub(crate) node: Node,
    pub(crate) src: &'d [u8],
}

/// Every live row of `table` in file order: each one loaded that no op took out, and each
/// one an op wrote.
pub(crate) fn rows(doc: &Document, table: Table) -> Result<Vec<Row<'_>>, ProjectionError> {
    rows_where(doc, table, |_| true)
}

/// [`rows`] whose bytes contain `text`; the rest are left unparsed.
pub(crate) fn rows_containing<'d>(
    doc: &'d Document,
    table: Table,
    text: &[u8],
) -> Result<Vec<Row<'d>>, ProjectionError> {
    let finder = memchr::memmem::Finder::new(text);
    rows_where(doc, table, |bytes| finder.find(bytes).is_some())
}

/// [`rows`] whose bytes `keep` accepts.
pub(crate) fn rows_where(
    doc: &Document,
    table: Table,
    keep: impl Fn(&[u8]) -> bool,
) -> Result<Vec<Row<'_>>, ProjectionError> {
    searched::note(table.into());
    let mut rows = Vec::new();
    for (id, anchor) in statements(doc, table)? {
        if doc.current(anchor).is_ok_and(|bytes| !keep(bytes)) {
            continue;
        }
        rows.extend(row_at(doc, table, id, anchor)?);
    }
    Ok(rows)
}

/// Hand `read` each of [`rows`] that can be read, with the list `skipped` the others go in. One
/// row is parsed at a time: all of a table's trees together can take many times the memory of the
/// save.
pub(crate) fn each_row<'d>(
    doc: &'d Document,
    table: Table,
    skipped: &mut Skipped,
    mut read: impl FnMut(Row<'d>, &mut Skipped),
) {
    for (id, anchor) in skipped.keep(statements(doc, table)).unwrap_or_default() {
        if let Some(row) = skipped.keep(row_at(doc, table, id, anchor)).flatten() {
            read(row, skipped);
        }
    }
}

/// The [`rows`] that can be read; the others are listed in `skipped`.
pub(crate) fn readable_rows<'d>(
    doc: &'d Document,
    table: Table,
    skipped: &mut Skipped,
) -> Vec<Row<'d>> {
    let mut rows = Vec::new();
    each_row(doc, table, skipped, |row, _| rows.push(row));
    rows
}

/// The id and anchor of each statement of `table` in file order, unparsed: each one loaded
/// that no op took out, tombstones among them, and each one an op wrote.
pub(crate) fn statements(
    doc: &Document,
    table: Table,
) -> Result<Vec<(u32, Anchor)>, ProjectionError> {
    let mut anchors: Vec<(u32, Anchor)> = doc.added().entries(table).collect();
    if let Some((index, key)) = table.loaded(doc)? {
        for entity in index.entities(key) {
            let anchor = Anchor::Original(entity.stmt);
            if let Ok(id) = u32::try_from(entity.id)
                && !doc.overlay().removed(anchor, doc.original())
            {
                anchors.push((id, anchor));
            }
        }
    }
    anchors.sort_by_key(|&(_, anchor)| anchor);
    Ok(anchors)
}

/// Row `id` of `table` as it stands now; `None` when the save holds no such row, holds its
/// tombstone, or an op took it out.
pub(crate) fn row(
    doc: &Document,
    table: Table,
    id: u32,
) -> Result<Option<Row<'_>>, ProjectionError> {
    let anchor = match doc.added().get(table, id) {
        Some(anchor) => Some(anchor),
        None => table
            .loaded(doc)?
            .and_then(|(index, key)| index.entity(key, u64::from(id)))
            .map(|entity| Anchor::Original(entity.stmt))
            .filter(|&anchor| !doc.overlay().removed(anchor, doc.original())),
    };
    match anchor {
        Some(anchor) => row_at(doc, table, id, anchor),
        None => Ok(None),
    }
}

/// The entity `anchor` holds, when it is row `id` of `table`.
pub(crate) fn row_at(
    doc: &Document,
    table: Table,
    id: u32,
    anchor: Anchor,
) -> Result<Option<Row<'_>>, ProjectionError> {
    let found = entity_at(doc, anchor).map_err(|source| ProjectionError::Entity {
        section: table.section(),
        id: u64::from(id),
        source,
    })?;
    Ok(found
        .filter(|(node, src)| node.key_str(src) == Some(id.to_string().as_str()))
        .map(|(node, src)| Row {
            id,
            anchor,
            node,
            src,
        }))
}
