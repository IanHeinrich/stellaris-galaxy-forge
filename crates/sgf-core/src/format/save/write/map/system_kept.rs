//! Why a system the file held is not deleted: an empire's capital or starting system is in
//! it, or it holds a wormhole or a megastructure added since the file was opened.

use crate::cst::Node;
use crate::document::Document;
use crate::entity::views::EntityKind;
use crate::format::save::added::{Table, row, rows_containing, rows_where};
use crate::format::save::galaxy::bypasses::{NATURAL, natural_wormholes};
use crate::format::save::read::colony::colony_of;
use crate::format::save::read::megastructures::MEGASTRUCTURES;
use crate::format::save::read::table_rows::{IdLines, live, some_id, some_ids};
use crate::format::save::searched;
use crate::format::save::write::fleets::standing_fleets::present_fleets;
use crate::format::save::write::teardown::StarbaseTeardown;
use crate::format::save::{entity, planet_entity, system_statement};
use crate::keys;
use crate::message::Message;
use crate::ops::rules::named;
use crate::ops::{OpError, SavedTable, Subject};
use crate::projections::read;
use crate::scan::{self, Value};
use crate::session::Session;

/// The `type` of a pre-FTL country, which goes with its homeworld.
pub(crate) const PRIMITIVE: &str = "primitive";

pub(crate) const CAPITAL: &str = "errors.reason.holds_capital";
const ADDED_WORMHOLE: &str = "errors.reason.holds_added_wormhole";
const ADDED_MEGASTRUCTURE: &str = "errors.reason.holds_added_megastructure";
const START: &str = "errors.reason.starting_system";
/// The starbase `type` of a nomad empire's capital arkship.
pub const CAPITAL_ARKSHIP: &str = "sarkship_capital";

/// Why a system is kept, by the key of the message that says so.
enum Kept {
    /// Deleting it would leave the save broken, or it holds a row an op added.
    Refused(&'static str),
    /// No deletion of a system holding it has been tried in game.
    Untried(&'static str),
}

/// Refuse the deletion of system `system`, whose planets are `planets`.
pub(crate) fn check(s: &Session, system: u32, planets: &[u32]) -> Result<(), OpError> {
    let reason = match holds(s, system, planets)? {
        Some(Kept::Refused(reason)) => Message::new(reason),
        Some(Kept::Untried(reason)) => {
            Message::new("errors.reason.untested").arg("reason", Message::new(reason))
        }
        None => return Ok(()),
    };
    Err(OpError::refused(
        Message::new("errors.op.system_kept")
            .arg("system", named(&s.graph, system))
            .arg("reason", reason),
    ))
}

/// What system `system` holds, or what names it, that keeps it.
fn holds(s: &Session, system: u32, planets: &[u32]) -> Result<Option<Kept>, OpError> {
    let doc = &s.doc;
    let anchor = system_statement(doc, system).ok_or(OpError::UnknownSystem(system))?;
    let (node, src) = entity(doc, Subject::System(system), anchor)?;
    let colonies = colonies(doc, planets)?;
    if capitals(doc, &colonies)?
        .iter()
        .any(|&(_, primitive)| !primitive)
        || holds_capital_arkship(s, system, &some_ids(&node, keys::STARBASES, src))?
    {
        return Ok(Some(Kept::Refused(CAPITAL)));
    }
    let naturals = natural_wormholes(doc, &s.graph.systems)?;
    let added = |id| doc.added().get(NATURAL, id).is_some();
    if naturals
        .iter()
        .any(|end| end.system == system && added(end.id))
    {
        return Ok(Some(Kept::Refused(ADDED_WORMHOLE)));
    }
    let rows = system_rows(doc, system, &node, src)?;
    if rows
        .iter()
        .any(|&id| doc.added().get(MEGASTRUCTURES, id).is_some())
    {
        return Ok(Some(Kept::Refused(ADDED_MEGASTRUCTURE)));
    }
    if starts_an_empire(doc, system) {
        return Ok(Some(Kept::Untried(START)));
    }
    Ok(None)
}

/// Whether a nomad empire's capital arkship stands in system `system`: one of its listed
/// `starbases`, or a starbase whose station's fleet is in its `fleet_presence`.
fn holds_capital_arkship(s: &Session, system: u32, starbases: &[u32]) -> Result<bool, OpError> {
    let doc = &s.doc;
    let mut found = Vec::new();
    for &id in starbases {
        found.extend(StarbaseTeardown::read(doc, id)?);
    }
    for fleet in present_fleets(s, system)? {
        found.extend(StarbaseTeardown::of_fleet(doc, fleet)?);
    }
    for starbase in &found {
        if carries_capital(doc, starbase)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether starbase `starbase` is a capital arkship, or has an empire's capital aboard.
pub(crate) fn carries_capital(
    doc: &Document,
    starbase: &StarbaseTeardown,
) -> Result<bool, OpError> {
    if starbase.kind == CAPITAL_ARKSHIP {
        return Ok(true);
    }
    let mut colonies = Vec::new();
    for &(table, id, _) in &starbase.dead {
        if table == SavedTable::Ship
            && let Some(ship) = live(doc, SavedTable::Ship, id)?
        {
            colonies.extend(colony_of(doc, &ship.node, ship.src));
        }
    }
    let capitals = capitals(doc, &colonies)?;
    Ok(capitals.iter().any(|&(_, primitive)| !primitive))
}

/// The colonies on `planets`.
fn colonies(doc: &Document, planets: &[u32]) -> Result<Vec<u32>, OpError> {
    let mut colonies = Vec::new();
    for &planet in planets {
        let (node, src) = planet_entity(doc, planet)?;
        colonies.extend(colony_of(doc, &node, src));
    }
    Ok(colonies)
}

/// The countries whose `capital` is one of `colonies`, each with whether it is pre-FTL.
pub(crate) fn capitals(doc: &Document, colonies: &[u32]) -> Result<Vec<(u32, bool)>, OpError> {
    if colonies.is_empty() {
        return Ok(Vec::new());
    }
    let lines = IdLines::new(keys::CAPITAL, colonies);
    let countries = rows_where(doc, Table::Entity(EntityKind::Country), |bytes| {
        lines.found_in(bytes)
    })?;
    Ok(countries
        .iter()
        .filter(|country| {
            some_id(&country.node, keys::CAPITAL, country.src)
                .is_some_and(|c| colonies.contains(&c))
        })
        .map(|country| {
            let kind = read::text(&country.node, keys::TYPE, country.src);
            (country.id, kind == PRIMITIVE)
        })
        .collect())
}

/// The live `megastructures` rows of system `system`, whose entry is `node`: those its list
/// names and those whose origin is the system.
pub(crate) fn system_rows(
    doc: &Document,
    system: u32,
    node: &Node,
    src: &[u8],
) -> Result<Vec<u32>, OpError> {
    let mut ids: Vec<u32> = Vec::new();
    for id in some_ids(node, keys::MEGASTRUCTURES, src) {
        if row(doc, MEGASTRUCTURES, id)?.is_some() {
            ids.push(id);
        }
    }
    // A row's origin is written in decimal, so a row without the system's digits is not there.
    let digits = system.to_string();
    for found in rows_containing(doc, MEGASTRUCTURES, digits.as_bytes())? {
        if read::origin(&found.node, found.src) == Some(system) && !ids.contains(&found.id) {
            ids.push(found.id);
        }
    }
    Ok(ids)
}

/// Whether a country's `starting_system`, which no op writes, is the system.
fn starts_an_empire(doc: &Document, system: u32) -> bool {
    searched::note(EntityKind::Country.into());
    let src = doc.original();
    doc.index().entities(keys::COUNTRY).iter().any(|country| {
        let Value::Block { open, close } = country.value else {
            return false;
        };
        let inner = scan::scan_range(src, open + 1..close).ok();
        let start = inner.and_then(|inner| Some(inner.section(keys::STARTING_SYSTEM)?.value));
        matches!(start, Some(Value::Scalar(id)) if id.slice(src) == system.to_string().as_bytes())
    })
}
