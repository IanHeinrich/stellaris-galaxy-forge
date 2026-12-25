//! The rows of a save's tables, for an op that rewrites whole entities: where one stands,
//! which ones hold a value, and the tombstone one leaves.

use std::collections::HashSet;

use memchr::memmem::Finder;

use crate::cst::Node;
use crate::document::Document;
use crate::entity::views::EntityKind;
use crate::format::save::added::Table;
use crate::format::save::alloc::{self, TableEnd};
use crate::format::save::write::megastructure_links::MEGASTRUCTURES;
use crate::format::save::write::precursor_marks;
use crate::format::save::{entity_at, planet_statement, system_statement};
use crate::keys;
use crate::ops::{Edit, OpError, Plan, SavedTable, Subject};
use crate::overlay::Anchor;
use crate::scan::Index;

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

/// What a system's deletion takes whole, which the shared writers leave alone rather than
/// edit before it becomes a tombstone: the system, its planets and the bypasses it takes. A
/// country that goes with it is written last, over whatever the writers edited.
#[derive(Clone, Copy, Default)]
pub(crate) struct Gone<'a> {
    pub(crate) system: Option<u32>,
    pub(crate) planets: &'a [u32],
    pub(crate) bypasses: &'a [u32],
}

/// Where entity `id` of `table` stands now; the entry there may be a tombstone.
pub(crate) fn locate(
    doc: &Document,
    table: SavedTable,
    id: u32,
) -> Result<Option<Anchor>, OpError> {
    let section = match table {
        SavedTable::System => return Ok(system_statement(doc, id)),
        SavedTable::Planet => return Ok(planet_statement(doc, id)?),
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
        SavedTable::DigSite => {
            if let Some(anchor) = doc.added().get(Table::DigSite, id) {
                return Ok(Some(anchor));
            }
            let inner = doc.inner_index(keys::ARCHAEOLOGICAL_SITES)?;
            return Ok(inner.and_then(|i| entry(i, keys::SITES, id)));
        }
        SavedTable::Leader => return locate_appended(doc, EntityKind::Leader.into(), id),
        SavedTable::FirstContact => {
            return inner_entry(doc, keys::FIRST_CONTACTS, keys::CONTACTS, id);
        }
        SavedTable::GalacticCommunity => return Ok(whole(doc, keys::GALACTIC_COMMUNITY)),
        SavedTable::SavedLeaders => return Ok(whole(doc, keys::SAVED_LEADERS)),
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
        SavedTable::Species => return locate_appended(doc, EntityKind::Species.into(), id),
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
        SavedTable::SpyNetwork => keys::SPY_NETWORKS,
        SavedTable::WaystationNetwork => keys::WAYSTATION_NETWORKS,
        SavedTable::FleetTemplate => keys::FLEET_TEMPLATE,
    };
    Ok(entry(doc.index(), section, id))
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

/// The edit for country `country`.
pub(crate) fn country_edit<'p>(
    plan: &'p mut Plan,
    doc: &Document,
    country: u32,
) -> Result<&'p mut Edit, OpError> {
    if locate(doc, SavedTable::Country, country)?.is_none() {
        return Err(OpError::UnknownCountry(country));
    }
    plan.edit_country(doc, country)
}

/// Write each of `bodies`, planets of `system`, as its tombstone, and drop the marks an added
/// precursor left on it.
pub(crate) fn tombstone_planets(
    plan: &mut Plan,
    doc: &Document,
    system: u32,
    bodies: &[u32],
) -> Result<(), OpError> {
    precursor_marks::forget_planets(plan, doc, bodies);
    for &id in bodies {
        let anchor = planet_statement(doc, id)?.ok_or(OpError::UnknownPlanet(id))?;
        let bytes = tombstoned(doc, anchor, id)?;
        plan.replace(doc, Subject::Planet { id, system }, anchor, bytes)?;
    }
    Ok(())
}

/// Write each of `dead` as its tombstone, over whatever was planned in it.
pub(crate) fn tombstone_all(
    plan: &mut Plan,
    doc: &Document,
    dead: &[(SavedTable, u32, Anchor)],
) -> Result<(), OpError> {
    for &(_, id, anchor) in dead {
        let bytes = tombstoned(doc, anchor, id)?;
        plan.supersede(doc, Subject::Record(anchor), anchor, bytes)?;
    }
    Ok(())
}
