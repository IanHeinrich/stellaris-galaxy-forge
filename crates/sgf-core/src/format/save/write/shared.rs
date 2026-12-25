//! The helpers several writers share: an entry written in its slot, a new row's culture, a
//! body tied to its megastructure, and where a body stands about its centre.

use std::collections::BTreeSet;

use crate::Span;
use crate::cst::{self, Node};
use crate::document::Document;
use crate::emit::inline;
use crate::format::save::alloc::{self, Slot, SlotTable};
use crate::format::save::lists_planet_megastructures;
use crate::format::save::read_spec::written_angle;
use crate::format::save::write::bodies::Stored;
use crate::format::save::write::flags::add_flags;
use crate::format::save::write::id_list::{Emptied, append, unlist};
use crate::format::save::write::place::{self, insert_key};
use crate::keys;
use crate::ops::rules::{Form, check_text};
use crate::ops::{Edit, Emitted, OpError, Plan, Subject};
use crate::overlay::Anchor;
use crate::projections::geometry::{Body, drawn_radius};
use crate::projections::read;
use crate::scan::Value;
use crate::views::OrbitPlacement;

/// The deposits an op added earlier that this one takes out, whichever writer finds them, their
/// slots settled together.
#[derive(Default)]
pub(crate) struct FreedDeposits {
    table: Option<SlotTable>,
    ids: BTreeSet<u32>,
}

impl FreedDeposits {
    /// Take out deposit `id`, which stands at `anchor`.
    pub(crate) fn free(
        &mut self,
        plan: &mut Plan,
        doc: &Document,
        id: u32,
        anchor: Anchor,
    ) -> Result<(), OpError> {
        let table = match &mut self.table {
            Some(table) => table,
            None => self.table.insert(SlotTable::deposits(doc)?),
        };
        self.ids.insert(id);
        table.free(plan, doc, Subject::Record(anchor), id, anchor)
    }

    pub(crate) const fn ids(&self) -> &BTreeSet<u32> {
        &self.ids
    }

    pub(crate) fn settle(self, plan: &mut Plan, doc: &Document) -> Result<(), OpError> {
        if let Some(table) = self.table {
            table.settle(plan, doc)?;
        }
        Ok(())
    }
}

/// Write an entry where `slot` stands: in place of its tombstone, indented as that was,
/// or at the end of `table`.
pub(crate) fn write_slot(
    plan: &mut Plan,
    doc: &Document,
    slot: Slot,
    table: &mut SlotTable,
    emitted: Emitted,
    entry: impl Fn(&[u8]) -> Vec<u8>,
) -> Result<(), OpError> {
    match slot {
        Slot::Reused {
            tombstone: tombstone @ Anchor::Original(_),
            ..
        } => {
            let indent = cst::indent_of(doc.original(), tombstone.start());
            let text = inline(indent, &entry(indent)).into_bytes();
            plan.replace(doc, emitted.subject(tombstone), tombstone, text)
        }
        // A tombstone a removal left in an appended slot carries its line with it.
        Slot::Reused { tombstone, .. } => {
            let subject = emitted.subject(tombstone);
            let current = doc.current(tombstone)?;
            let span = alloc::statement_span(current)
                .ok_or_else(|| subject.parse_error(0, "the tombstone holds no statement"))?;
            let indent = cst::indent_of(current, span.start);
            let text = inline(indent, &entry(indent));
            let bytes = [
                &current[..span.start],
                text.as_bytes(),
                &current[span.end..],
            ]
            .concat();
            plan.replace(doc, subject, tombstone, bytes)
        }
        Slot::Appended { .. } => {
            let text = table.end.shape(entry(table.end.indent()));
            plan.emit(emitted, table.end.at(), text);
            Ok(())
        }
    }
}

/// The edit for country `id`, refused when a deletion has left its tombstone.
pub(crate) fn live_country<'p>(
    plan: &'p mut Plan,
    doc: &Document,
    id: u32,
) -> Result<&'p mut Edit, OpError> {
    let edit = plan.edit_country(doc, id)?;
    match edit.entity()?.scalar_span() {
        Some(_) => Err(OpError::UnknownCountry(id)),
        None => Ok(edit),
    }
}

/// The countries an op has rewritten since the file was opened, the only ones that can list
/// an entity an op added.
pub(crate) fn rewritten_countries(doc: &Document) -> Vec<u32> {
    doc.index()
        .entities(keys::COUNTRY)
        .iter()
        .filter(|country| doc.overlay().has_original_at(country.stmt.start))
        .filter(|country| matches!(country.value, Value::Block { .. }))
        .filter_map(|country| u32::try_from(country.id).ok())
        .collect()
}

/// Refuse a `graphical_culture` that cannot be written bare.
pub(crate) fn check_culture(culture: Option<&str>) -> Result<(), OpError> {
    match culture {
        Some(culture) => check_text("errors.what.graphical_culture", culture, Form::Bare),
        None => Ok(()),
    }
}

/// The `graphical_culture` a new row of country `owner` names: `own`, or the country's when
/// that is `None`. An unknown country is refused.
pub(crate) fn row_culture(
    plan: &mut Plan,
    doc: &Document,
    owner: Option<u32>,
    own: Option<&str>,
) -> Result<Option<String>, OpError> {
    let owners = match owner {
        Some(owner) => {
            let edit = plan.edit_country(doc, owner)?;
            read::scalar(edit.entity()?, keys::GRAPHICAL_CULTURE, &edit.buf).map(str::to_owned)
        }
        None => None,
    };
    Ok(own.map(str::to_owned).or(owners))
}

/// Tie the body `edit` holds to row `id`, with the planet flags `flags`, each with its date.
pub(crate) fn tie(
    doc: &Document,
    edit: &mut Edit,
    id: u32,
    flags: &[(&str, String)],
) -> Result<(), OpError> {
    name_row(doc, edit, id)?;
    add_flags(edit, flags, &place::planet::FLAGS)
}

/// Have the planet `edit` holds name row `id`, in the form it names one in or else its save
/// does. A list keeps its other ids, and one it has already; a `megastructure` key that names another row gives way,
/// as it can name one the table no longer holds.
pub(crate) fn name_row(doc: &Document, edit: &mut Edit, id: u32) -> Result<(), OpError> {
    let planet = edit.entity()?;
    if read::ids(planet, keys::MEGASTRUCTURES, &edit.buf).contains(&id) {
        return Ok(());
    }
    let listed = planet.find(keys::MEGASTRUCTURES, &edit.buf).is_some();
    let named = planet.find(keys::MEGASTRUCTURE, &edit.buf).is_some();
    if named && !listed {
        edit.set_scalar(&[keys::MEGASTRUCTURE], id.to_string())
    } else if listed || lists_planet_megastructures(doc) {
        append(edit, &place::planet::MEGASTRUCTURES, &[id])
    } else {
        insert_key(edit, &[], &place::planet::MEGASTRUCTURE, |_| {
            format!("{}={id}", keys::MEGASTRUCTURE)
        })
    }
}

/// Have the planet `edit` holds name none of rows `ids`, its list going with its last id. A
/// `megastructure` key naming one of them names row `newest` instead, as the game's key names
/// the row written last, and goes when there is none.
pub(crate) fn unname_rows(
    edit: &mut Edit,
    ids: &[u32],
    newest: Option<u32>,
) -> Result<(), OpError> {
    let gone: Vec<&Node> = edit
        .entity()?
        .find_all(keys::MEGASTRUCTURE, &edit.buf)
        .filter(|key| {
            key.scalar_str(&edit.buf)
                .and_then(|t| t.parse().ok())
                .is_some_and(|id| ids.contains(&id))
        })
        .collect();
    let (values, spans): (Vec<Span>, Vec<Span>) = gone
        .into_iter()
        .map(|key| (key.value_span(), key.span()))
        .unzip();
    let kept = match (newest, values.first()) {
        (Some(newest), Some(&value)) => {
            edit.replace_span(value, newest.to_string());
            1
        }
        _ => 0,
    };
    for span in spans.into_iter().skip(kept) {
        edit.bytes().remove_statement(span);
    }
    unlist(edit, keys::MEGASTRUCTURES, ids, Emptied::Drop)?;
    Ok(())
}

/// Where `body` stands about the point a spec with `moon_of` places it from.
pub(crate) fn placement(stored: &[Stored], body: &Body, moon_of: Option<u32>) -> OrbitPlacement {
    let centre = moon_of
        .and_then(|parent| stored.iter().find(|b| b.body.id == parent))
        .map_or((0.0, 0.0), |parent| parent.body.at);
    let radius = drawn_radius(body.at, centre, Some(body.orbit));
    OrbitPlacement {
        radius,
        angle: written_angle(centre, body.at, radius),
    }
}
