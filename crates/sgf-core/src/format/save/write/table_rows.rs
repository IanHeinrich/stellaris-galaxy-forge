//! The rows of a save's tables, for an op that rewrites whole entities: the edit of one and the
//! tombstone one leaves.

use crate::document::Document;
use crate::format::save::alloc;
use crate::format::save::planet_statement;
use crate::format::save::read::table_rows::locate;
use crate::format::save::write::empires::precursor_marks;
use crate::ops::{Edit, OpError, Plan, Subject};
use crate::overlay::Anchor;
use crate::validate::links::Table;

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

/// What a deletion or a removal takes whole, which the shared writers leave alone rather than
/// edit before it goes: systems, their planets and the bypasses it takes. A
/// country that goes with it is written last, over whatever the writers edited.
#[derive(Clone, Copy, Default)]
pub(crate) struct Gone<'a> {
    pub(crate) systems: &'a [u32],
    pub(crate) planets: &'a [u32],
    pub(crate) bypasses: &'a [u32],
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
    if locate(doc, Table::Country, country)?.is_none() {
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
    dead: &[(Table, u32, Anchor)],
) -> Result<(), OpError> {
    for &(_, id, anchor) in dead {
        let bytes = tombstoned(doc, anchor, id)?;
        plan.supersede(doc, Subject::Record(anchor), anchor, bytes)?;
    }
    Ok(())
}
