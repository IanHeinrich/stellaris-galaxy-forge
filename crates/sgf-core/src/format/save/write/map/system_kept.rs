//! Why a system the file held is not deleted: an empire's capital is in it, or it holds a wormhole
//! or a megastructure added since the file was opened.

use crate::cst::Node;
use crate::document::Document;
use crate::format::save::added::{row, rows_containing, rows_where};
use crate::format::save::galaxy::bypasses::natural_wormholes;
use crate::format::save::read::colony::colony_of;
use crate::format::save::read::table_rows::{IdLines, live, some_id, some_ids};
use crate::format::save::write::fleets::standing_fleets::present_fleets;
use crate::format::save::write::teardown::StarbaseTeardown;
use crate::format::save::{entity, planet_entity, system_statement};
use crate::keys;
use crate::message::Message;
use crate::ops::rules::named;
use crate::ops::{OpError, Subject};
use crate::projections::read;
use crate::session::Session;
use crate::validate::links::Table;

/// The `type` of a pre-FTL country, which goes with its homeworld.
pub(crate) const PRIMITIVE: &str = "primitive";

pub(crate) const CAPITAL: &str = "errors.reason.holds_capital";
const ADDED_WORMHOLE: &str = "errors.reason.holds_added_wormhole";
const ADDED_MEGASTRUCTURE: &str = "errors.reason.holds_added_megastructure";
/// The starbase `type` of a nomad empire's capital arkship.
pub const CAPITAL_ARKSHIP: &str = "sarkship_capital";

/// Refuse the deletion of system `system`, whose planets are `planets`.
pub(crate) fn check(s: &Session, system: u32, planets: &[u32]) -> Result<(), OpError> {
    let Some(reason) = holds(s, system, planets)? else {
        return Ok(());
    };
    Err(OpError::refused(
        Message::new("errors.op.system_kept")
            .arg("system", named(&s.graph, system))
            .arg("reason", Message::new(reason)),
    ))
}

/// Why system `system` is kept, by the key of the message that says so.
fn holds(s: &Session, system: u32, planets: &[u32]) -> Result<Option<&'static str>, OpError> {
    let doc = &s.doc;
    let anchor = system_statement(doc, system).ok_or(OpError::UnknownSystem(system))?;
    let (node, src) = entity(doc, Subject::System(system), anchor)?;
    let colonies = colonies(doc, planets)?;
    if capitals(doc, &colonies)?
        .iter()
        .any(|&(_, primitive)| !primitive)
        || holds_capital_arkship(s, system, &some_ids(&node, keys::STARBASES, src))?
    {
        return Ok(Some(CAPITAL));
    }
    let naturals = natural_wormholes(doc, &s.graph.systems)?;
    let added = |id| doc.added().get(Table::Wormhole, id).is_some();
    if naturals
        .iter()
        .any(|end| end.system == system && added(end.id))
    {
        return Ok(Some(ADDED_WORMHOLE));
    }
    let rows = system_rows(doc, system, &node, src)?;
    if rows
        .iter()
        .any(|&id| doc.added().get(Table::Megastructure, id).is_some())
    {
        return Ok(Some(ADDED_MEGASTRUCTURE));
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
        found.extend(StarbaseTeardown::of_fleet(s, fleet)?);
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
        if table == Table::Ship
            && let Some(ship) = live(doc, Table::Ship, id)?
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
    let countries = rows_where(doc, Table::Country, |bytes| lines.found_in(bytes))?;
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
        if row(doc, Table::Megastructure, id)?.is_some() {
            ids.push(id);
        }
    }
    // A row's origin is written in decimal, so a row without the system's digits is not there.
    let digits = system.to_string();
    for found in rows_containing(doc, Table::Megastructure, digits.as_bytes())? {
        if read::origin(&found.node, found.src) == Some(system) && !ids.contains(&found.id) {
            ids.push(found.id);
        }
    }
    Ok(ids)
}
