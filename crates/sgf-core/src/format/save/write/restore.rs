//! `RestoreEntities`, the inverse of an op that rewrites whole save entities, and what
//! such an op uses to find an entity, keep it for the inverse and leave its tombstone.

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, HashSet};

use memchr::memmem::Finder;

use crate::cst::Node;
use crate::document::Document;
use crate::entity::views::EntityKind;
use crate::format::save::added::Table;
use crate::format::save::alloc::{self, SlotTable, TableEnd};
use crate::format::save::event_targets;
use crate::format::save::galaxy::bypasses::NATURAL;
use crate::format::save::write::megastructure_links::MEGASTRUCTURES;
use crate::format::save::{
    entity_at, entity_in, planet_statement, planet_system, system_statement,
};
use crate::keys;
use crate::message::Message;
use crate::ops::{
    Edit, Emitted, Op, OpError, Plan, Planned, SavedEntity, SavedTable, Subject, restored_inverse,
};
use crate::overlay::Anchor;
use crate::scan::Index;
use crate::session::Session;

pub(crate) fn plan_restore(
    plan: &mut Plan,
    s: &Session,
    description: &Message,
    entities: &[SavedEntity],
) -> Result<Planned, OpError> {
    let mut saved = Saved::default();
    for entity in entities {
        let SavedEntity { table, id, text } = entity;
        let (table, id) = (*table, *id);
        if !holds(table, id, text) {
            return Err(OpError::EntityMismatch { table, id });
        }
        let found = locate(&s.doc, table, id)?;
        if let Some(rows) = AddedRows::of(table) {
            if text.is_empty() {
                let anchor = found
                    .filter(|&anchor| rows.wrote(&s.doc, id, anchor))
                    .ok_or(OpError::UnknownEntity { table, id })?;
                saved.keep(&s.doc, table, id, anchor)?;
                take_out(plan, &s.doc, id, anchor)?;
                continue;
            }
            if found.is_none() {
                rows.put_back(plan, &s.doc, id, text)?;
                saved.absent(table, id);
                continue;
            }
        }
        let anchor = found.ok_or(OpError::UnknownEntity { table, id })?;
        let subject = match table {
            SavedTable::System => Subject::System(id),
            SavedTable::Country => Subject::Country(id),
            SavedTable::GlobalFlags => Subject::Flags,
            // A planet written back, or deleted again, re-reads the bodies of the system the
            // entity it becomes names, or else of the one it replaces.
            SavedTable::Planet => match planet_origin(text.as_bytes(), id)
                .or_else(|| planet_origin(s.doc.current(anchor).ok()?, id))
            {
                Some(system) => Subject::Planet { id, system },
                None => Subject::Record(anchor),
            },
            _ => Subject::Record(anchor),
        };
        saved.keep(&s.doc, table, id, anchor)?;
        plan.replace(&s.doc, subject, anchor, text.clone().into_bytes())?;
    }
    Ok(Planned {
        description: description.clone(),
        inverse: saved.undoing(description),
    })
}

/// Take out row `id`, which an op added, at `anchor`. A slot it took from a dead row gets that
/// one's tombstone back, and one inserted past the end of the table goes with it.
pub(crate) fn take_out(
    plan: &mut Plan,
    doc: &Document,
    id: u32,
    anchor: Anchor,
) -> Result<(), OpError> {
    let subject = Subject::Record(anchor);
    match alloc::tombstone_id(id) {
        before if before != id => {
            plan.replace(doc, subject, anchor, tombstoned(doc, anchor, before)?)
        }
        _ => plan.erase(doc, subject, anchor),
    }
}

/// Whether `text` is one statement standing for entity `id` of `table`: the entity or its
/// tombstone, one of the sections written back whole, or nothing for a bypass or natural
/// wormhole row a deletion emptied and for a row an op added.
fn holds(table: SavedTable, id: u32, text: &str) -> bool {
    let is_section = |key| id == 0 && statement_key(text, false).as_deref() == Some(key);
    match table {
        SavedTable::DeadMegastructures => is_section(keys::DEAD_MEGA_STRUCTURE),
        SavedTable::Clusters => is_section(keys::CLUSTERS),
        SavedTable::GalacticCommunity => is_section(keys::GALACTIC_COMMUNITY),
        SavedTable::SavedLeaders => is_section(keys::SAVED_LEADERS),
        SavedTable::LastCreatedLeader => id == 0 && is_counter(text, keys::LAST_CREATED_LEADER),
        SavedTable::GlobalFlags => is_section(keys::FLAGS),
        SavedTable::Bypass | SavedTable::NaturalWormhole if text.is_empty() => true,
        _ if text.is_empty() && AddedRows::of(table).is_some() => true,
        SavedTable::EventTarget => {
            statement_key(text, false).as_deref() == Some(keys::SAVED_EVENT_TARGET)
        }
        _ => statement_key(text, true).and_then(|key| key.parse().ok()) == Some(id),
    }
}

/// The key of the one statement `text` holds, when it holds exactly one block, or with
/// `tombstone` the scalar `none`.
fn statement_key(text: &str, tombstone: bool) -> Option<String> {
    let bytes = text.as_bytes();
    let root = crate::cst::parse(bytes, 0).ok()?;
    let [node] = root.children() else {
        return None;
    };
    let dead = tombstone && node.scalar_str(bytes) == Some("none");
    if node.scalar_span().is_some() && !dead {
        return None;
    }
    node.key_str(bytes).map(str::to_owned)
}

/// Whether `text` is the one statement `key=<id>`.
fn is_counter(text: &str, key: &str) -> bool {
    let bytes = text.as_bytes();
    let Ok(root) = crate::cst::parse(bytes, 0) else {
        return false;
    };
    matches!(root.children(), [node] if node.key_str(bytes) == Some(key)
        && node.scalar_str(bytes).is_some_and(|id| id.parse::<u32>().is_ok()))
}

/// The system of the planet entity `bytes` hold; `None` for a tombstone.
fn planet_origin(bytes: &[u8], id: u32) -> Option<u32> {
    let node = entity_in(bytes).ok()??;
    planet_system(&node, bytes, id).ok()
}

/// What a system's deletion takes whole, which the shared writers leave alone rather than
/// edit before it becomes a tombstone: the system, its planets and the bypasses it takes. A
/// country that goes with it is written last, over whatever the writers edited.
#[derive(Clone, Copy, Default)]
pub(crate) struct Gone<'a> {
    pub(crate) system: Option<u32>,
    pub(crate) planets: &'a [u32],
    pub(crate) bypasses: &'a [u32],
}

/// The whole statement of each entity an op rewrites, as it stood before, keyed by table
/// and id: what its inverse writes back.
#[derive(Default)]
pub(crate) struct Saved(BTreeMap<(SavedTable, u32), String>);

impl Saved {
    pub(crate) fn keep(
        &mut self,
        doc: &Document,
        table: SavedTable,
        id: u32,
        anchor: Anchor,
    ) -> Result<(), OpError> {
        if let Entry::Vacant(vacant) = self.0.entry((table, id)) {
            vacant.insert(String::from_utf8_lossy(doc.current(anchor)?).into_owned());
        }
        Ok(())
    }

    /// Keep entity `id` of `table` where it stands now, if it stands anywhere.
    pub(crate) fn keep_held(
        &mut self,
        doc: &Document,
        table: SavedTable,
        id: u32,
    ) -> Result<(), OpError> {
        match locate(doc, table, id)? {
            Some(anchor) => self.keep(doc, table, id, anchor),
            None => Ok(()),
        }
    }

    /// Have the inverse take out entity `id` of `table`, which the op adds.
    pub(crate) fn absent(&mut self, table: SavedTable, id: u32) {
        self.0.insert((table, id), String::new());
    }

    /// The inverse that undoes the edit described as `description`.
    pub(crate) fn undoing(self, description: &Message) -> Op {
        restored_inverse(description, self.entities())
    }

    fn entities(self) -> Vec<SavedEntity> {
        self.0
            .into_iter()
            .map(|((table, id), text)| SavedEntity { table, id, text })
            .collect()
    }

    pub(crate) fn inverse(self, description: Message) -> Op {
        Op::RestoreEntities {
            description,
            entities: self.entities(),
        }
    }
}

/// The inverse of what `edit` plans in entity `id` of `table`: `same`, the op itself with the
/// old value, when `undo`, which plans what `same` would, writes the old bytes back; else the
/// [`Op::RestoreEntities`] that writes the entity back whole. A number, a line or a block
/// another tool wrote may not come back from the same op.
pub(crate) fn exact_inverse(
    doc: &Document,
    edit: &Edit,
    (table, id): (SavedTable, u32),
    description: &Message,
    same: Op,
    undo: impl FnOnce(&mut Edit) -> Result<(), OpError>,
) -> Result<Op, OpError> {
    let mut undone = edit.planned(doc)?;
    if undo(&mut undone).is_ok() && undone.written()? == edit.buf {
        return Ok(same);
    }
    let mut saved = Saved::default();
    saved.keep(doc, table, id, edit.stmt)?;
    Ok(saved.undoing(description))
}

/// Where entity `id` of `table` stands now, a tombstone included.
pub(crate) fn locate(
    doc: &Document,
    table: SavedTable,
    id: u32,
) -> Result<Option<Anchor>, OpError> {
    let section = match table {
        SavedTable::System => return Ok(system_statement(doc, id)),
        SavedTable::Planet => {
            if let Some(anchor) = planet_statement(doc, id)? {
                return Ok(Some(anchor));
            }
            return Ok(SlotTable::planets(doc)?.dead_slot(id));
        }
        SavedTable::Fleet => return locate_appended(doc, EntityKind::Fleet.into(), id),
        SavedTable::Ship => return locate_appended(doc, EntityKind::Ship.into(), id),
        SavedTable::Starbase => return locate_appended(doc, EntityKind::Starbase.into(), id),
        SavedTable::ConstructionQueue => {
            return locate_appended(doc, Table::ConstructionQueue, id);
        }
        SavedTable::ConstructionItem => {
            return inner_entry(doc, keys::ITEM_MGR, keys::ITEMS, id);
        }
        SavedTable::Megastructure => {
            return Ok(doc
                .added()
                .get(MEGASTRUCTURES, id)
                .or_else(|| entry(doc.index(), keys::MEGASTRUCTURES, id)));
        }
        SavedTable::Bypass => {
            return Ok(doc
                .added()
                .get(Table::Bypass, id)
                .or_else(|| entry(doc.index(), keys::BYPASSES, id)));
        }
        SavedTable::Deposit => {
            return Ok(doc
                .added()
                .get(EntityKind::Deposit, id)
                .or_else(|| entry(doc.index(), keys::DEPOSIT, id)));
        }
        SavedTable::NaturalWormhole => {
            return Ok(doc
                .added()
                .get(NATURAL, id)
                .or_else(|| entry(doc.index(), keys::NATURAL_WORMHOLES, id)));
        }
        SavedTable::DigSite => {
            if let Some(anchor) = doc.added().get(Table::DigSite, id) {
                return Ok(Some(anchor));
            }
            let inner = doc.inner_index(keys::ARCHAEOLOGICAL_SITES)?;
            return Ok(inner.and_then(|i| entry(i, keys::SITES, id)));
        }
        // An added leader who took a dead slot of the file and went with their ship or country
        // left a tombstone of their own there.
        SavedTable::Leader => {
            return match locate_appended(doc, EntityKind::Leader.into(), id)? {
                Some(anchor) => Ok(Some(anchor)),
                None => Ok(SlotTable::leaders(doc)?.dead_slot(id)),
            };
        }
        SavedTable::FirstContact => {
            return inner_entry(doc, keys::FIRST_CONTACTS, keys::CONTACTS, id);
        }
        SavedTable::GalacticCommunity => return Ok(whole(doc, keys::GALACTIC_COMMUNITY)),
        SavedTable::SavedLeaders => return Ok(whole(doc, keys::SAVED_LEADERS)),
        SavedTable::LastCreatedLeader => return Ok(whole(doc, keys::LAST_CREATED_LEADER)),
        SavedTable::Ideology => return inner_entry(doc, keys::IDEOLOGIES, keys::IDEOLOGIES, id),
        SavedTable::CouncilPosition => {
            return inner_entry(doc, keys::COUNCIL_POSITIONS, keys::COUNCIL_POSITIONS, id);
        }
        SavedTable::Situation => return inner_entry(doc, keys::SITUATIONS, keys::SITUATIONS, id),
        SavedTable::Storm => return inner_entry(doc, keys::STORMS, keys::STORMS, id),
        SavedTable::PsionicAura => {
            return inner_entry(doc, keys::PSIONIC_AURAS, keys::PSIONIC_AURAS, id);
        }
        SavedTable::AstralRift => return inner_entry(doc, keys::ASTRAL_RIFTS, keys::RIFTS, id),
        SavedTable::DeadMegastructures => return Ok(whole(doc, keys::DEAD_MEGA_STRUCTURE)),
        SavedTable::Clusters => return Ok(whole(doc, keys::CLUSTERS)),
        SavedTable::Species => return locate_appended(doc, EntityKind::Species.into(), id),
        SavedTable::GlobalFlags => return Ok(whole(doc, keys::FLAGS)),
        SavedTable::EventTarget => {
            return Ok(event_targets::statements(doc).get(id as usize).copied());
        }
        SavedTable::Country => keys::COUNTRY,
        SavedTable::Colony => keys::COLONY,
        SavedTable::PopGroup => keys::POP_GROUPS,
        SavedTable::PopJob => keys::POP_JOBS,
        SavedTable::District => keys::DISTRICTS,
        SavedTable::ZoneSlot => keys::ZONE_SLOTS,
        SavedTable::Zone => keys::ZONES,
        SavedTable::Building => keys::BUILDINGS,
        SavedTable::Army => keys::ARMY,
        SavedTable::Federation => keys::FEDERATION,
        SavedTable::PatronRelation => keys::PATRON_RELATIONS,
        SavedTable::Sector => keys::SECTORS,
        SavedTable::SpyNetwork => keys::SPY_NETWORKS,
        SavedTable::WaystationNetwork => keys::WAYSTATION_NETWORKS,
        SavedTable::FleetTemplate => keys::FLEET_TEMPLATE,
    };
    Ok(entry(doc.index(), section, id))
}

/// The rows of an outpost, a leader or a paragon, which an undo takes out and puts back.
#[derive(Clone, Copy)]
enum AddedRows {
    Table(Table),
    EventTargets,
}

impl AddedRows {
    fn of(table: SavedTable) -> Option<Self> {
        Some(Self::Table(match table {
            SavedTable::Fleet => EntityKind::Fleet.into(),
            SavedTable::Ship => EntityKind::Ship.into(),
            SavedTable::Starbase => EntityKind::Starbase.into(),
            SavedTable::ConstructionQueue => Table::ConstructionQueue,
            SavedTable::Leader => EntityKind::Leader.into(),
            SavedTable::Species => EntityKind::Species.into(),
            SavedTable::EventTarget => return Some(Self::EventTargets),
            _ => return None,
        }))
    }

    /// Whether an op wrote row `id`, which stands at `anchor`.
    fn wrote(self, doc: &Document, id: u32, anchor: Anchor) -> bool {
        match self {
            Self::Table(table) => doc.added().get(table, id) == Some(anchor),
            Self::EventTargets => anchor.is_inserted(),
        }
    }

    /// Write row `id` back as `text`, where an add wrote it.
    fn put_back(self, plan: &mut Plan, doc: &Document, id: u32, text: &str) -> Result<(), OpError> {
        let text = text.as_bytes().to_vec();
        let at = match self {
            Self::Table(table) => {
                let slots = SlotTable::of(doc, table)?;
                if let Some(slot) = slots.dead_slot(alloc::tombstone_id(id)) {
                    return plan.replace(doc, Subject::Record(slot), slot, text);
                }
                slots.end.at()
            }
            Self::EventTargets => event_targets::insert_at(doc).0,
        };
        plan.emit(Emitted::Record, at, text);
        Ok(())
    }
}

/// Where row `id` of `table` stands: one an op added, one the file held, or the tombstone of an
/// added one.
fn locate_appended(doc: &Document, table: Table, id: u32) -> Result<Option<Anchor>, OpError> {
    if let Some(anchor) = doc.added().get(table, id) {
        return Ok(Some(anchor));
    }
    let Some((index, key)) = table.loaded(doc)? else {
        return Ok(None);
    };
    // The slot of a dead row the file held may hold one an op added since.
    if let Some(anchor) = entry(index, key, id).filter(|&slot| !doc.added().holds(slot)) {
        return Ok(Some(anchor));
    }
    if index.section(key).is_none() {
        return Ok(None);
    }
    let rows = alloc::appended(doc, TableEnd::of(doc, table)?.at());
    Ok(rows.iter().find(|row| row.id == id).map(|row| row.anchor))
}

/// The statement of row `id` under `key` in the top-level section `section`.
fn inner_entry(
    doc: &Document,
    section: &str,
    key: &str,
    id: u32,
) -> Result<Option<Anchor>, OpError> {
    Ok(doc.inner_index(section)?.and_then(|i| entry(i, key, id)))
}

/// A line `key=<id>` per id, which passes over a row whose original bytes name none of the ids
/// before it is parsed. With `key` empty, a line matches the id under any key.
pub(crate) struct IdLines {
    /// The one line, or the `key=` each of several opens with.
    opening: Finder<'static>,
    /// The ids in decimal, when there are several: a search for each line on its own would read
    /// a late save's planets once per id.
    ids: Option<HashSet<Vec<u8>>>,
}

impl IdLines {
    pub(crate) fn new(key: &str, ids: &[u32]) -> Self {
        let (opening, ids) = match ids {
            [id] => (format!("{key}={id}\n"), None),
            _ => {
                let ids = ids.iter().map(|id| id.to_string().into_bytes());
                (format!("{key}="), Some(ids.collect()))
            }
        };
        Self {
            opening: Finder::new(opening.as_bytes()).into_owned(),
            ids,
        }
    }

    /// Whether `bytes` hold one of the lines.
    pub(crate) fn found_in(&self, bytes: &[u8]) -> bool {
        let Some(ids) = &self.ids else {
            return self.opening.find(bytes).is_some();
        };
        let opening = self.opening.needle().len();
        !ids.is_empty()
            && self.opening.find_iter(bytes).any(|at| {
                let value = &bytes[at + opening..];
                let digits = value.iter().take_while(|b| b.is_ascii_digit()).count();
                value.get(digits) == Some(&b'\n') && ids.contains(&value[..digits])
            })
    }
}

/// The live rows of `table`, one the file held and no op wrote, standing under `key` in
/// `index`, whose original bytes `bytes` accepts and whose current entity `keep` accepts.
pub(crate) fn live_where<'d>(
    doc: &'d Document,
    table: SavedTable,
    index: Option<&Index>,
    key: &str,
    bytes: impl Fn(&[u8]) -> bool,
    keep: impl Fn(&Node, &[u8]) -> bool,
) -> Result<Vec<(u32, Found<'d>)>, OpError> {
    let Some(index) = index else {
        return Ok(Vec::new());
    };
    let src = doc.original();
    let mut found = Vec::new();
    for entity in index.entities(key) {
        let Ok(id) = u32::try_from(entity.id) else {
            continue;
        };
        if !bytes(entity.stmt.slice(src)) {
            continue;
        }
        if let Some(row) = live(doc, table, id)?
            && keep(&row.node, row.src)
        {
            found.push((id, row));
        }
    }
    Ok(found)
}

/// The top-level statement `key`.
fn whole(doc: &Document, key: &str) -> Option<Anchor> {
    let section = doc.index().section(key)?;
    Some(Anchor::Original(section.stmt))
}

/// The statement of entity `id` in `index`'s section `section`.
pub(crate) fn entry(index: &Index, section: &str, id: u32) -> Option<Anchor> {
    index
        .entity(section, u64::from(id))
        .map(|e| Anchor::Original(e.stmt))
}

/// The live entity entity `id` of `table` stands for now, with its statement.
pub(crate) fn live(
    doc: &Document,
    table: SavedTable,
    id: u32,
) -> Result<Option<Found<'_>>, OpError> {
    let Some(anchor) = locate(doc, table, id)? else {
        return Ok(None);
    };
    let found = entity_at(doc, anchor)
        .map_err(|e| Subject::Record(anchor).parse_error(e.offset, e.reason))?;
    Ok(found.map(|(node, src)| Found { anchor, node, src }))
}

/// Whether entity `id` of `table` is live, read off the brace its entry opens with: [`live`]
/// parses the whole of it, and a late save's country is megabytes.
pub(crate) fn is_live(doc: &Document, table: SavedTable, id: u32) -> Result<bool, OpError> {
    let Some(anchor) = locate(doc, table, id)? else {
        return Ok(false);
    };
    let mut entry = doc.current(anchor)?.splitn(2, |&b| b == b'=');
    let value = entry.nth(1).unwrap_or_default();
    Ok(value.trim_ascii_start().starts_with(b"{"))
}

pub(crate) struct Found<'a> {
    pub(crate) anchor: Anchor,
    pub(crate) node: Node,
    pub(crate) src: &'a [u8],
}

/// The bytes at `anchor` with the statement they hold made entity `id`'s tombstone, the
/// whitespace around it kept.
pub(crate) fn tombstoned(doc: &Document, anchor: Anchor, id: u32) -> Result<Vec<u8>, OpError> {
    let current = doc.current(anchor)?;
    let span = alloc::statement_span(current)
        .ok_or_else(|| Subject::Record(anchor).parse_error(0, "no statement stands there"))?;
    Ok([
        &current[..span.start],
        alloc::tombstone(id).as_bytes(),
        &current[span.end..],
    ]
    .concat())
}

/// The edit for country `country`, its statement kept for the inverse.
pub(crate) fn country_edit<'p>(
    plan: &'p mut Plan,
    doc: &Document,
    saved: &mut Saved,
    country: u32,
) -> Result<&'p mut Edit, OpError> {
    let anchor =
        locate(doc, SavedTable::Country, country)?.ok_or(OpError::UnknownCountry(country))?;
    saved.keep(doc, SavedTable::Country, country, anchor)?;
    plan.edit_country(doc, country)
}

/// Write each of `bodies`, planets of `system`, as its tombstone, keeping what stood there for
/// the inverse.
pub(crate) fn tombstone_planets(
    plan: &mut Plan,
    doc: &Document,
    saved: &mut Saved,
    system: u32,
    bodies: &[u32],
) -> Result<(), OpError> {
    for &id in bodies {
        let anchor = planet_statement(doc, id)?.ok_or(OpError::UnknownPlanet(id))?;
        saved.keep(doc, SavedTable::Planet, id, anchor)?;
        let bytes = tombstoned(doc, anchor, id)?;
        plan.replace(doc, Subject::Planet { id, system }, anchor, bytes)?;
    }
    Ok(())
}

/// Write each of `dead` as its tombstone, over whatever was planned in it, keeping what stood
/// there for the inverse.
pub(crate) fn tombstone_all(
    plan: &mut Plan,
    doc: &Document,
    saved: &mut Saved,
    dead: &[(SavedTable, u32, Anchor)],
) -> Result<(), OpError> {
    for &(table, id, anchor) in dead {
        saved.keep(doc, table, id, anchor)?;
        let bytes = tombstoned(doc, anchor, id)?;
        plan.supersede(doc, Subject::Record(anchor), anchor, bytes)?;
    }
    Ok(())
}
