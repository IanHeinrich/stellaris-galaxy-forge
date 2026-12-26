//! `SetEmpireEthics`, `AddCivic` and `RemoveCivic`: what an empire believes and the civics of
//! its government. A civic can bring a council seat, which goes with it.

use crate::document::Document;
use crate::emit::quoted;
use crate::format::save::read::government::{ethos, government, held_ethics, keys_of, listed};
use crate::format::save::read::table_rows::{live, some_id, some_ids};
use crate::format::save::write::id_list::unlist;
use crate::format::save::write::lists;
use crate::format::save::write::table_rows::{country_edit, tombstone_all};
use crate::format::save::write::text_list;
use crate::keys;
use crate::message::{Message, MessageList};
use crate::ops::rules::modifiers::listed_once;
use crate::ops::rules::{Form, check_text, named_country, refused_of};
use crate::ops::{Edit, OpError, Plan, PreFtlGovernment};
use crate::projections::read;
use crate::session::Session;
use crate::validate::links::Table;
use crate::views::government::standard_seat;

/// What an empire believes: the whole set of its `ethos`, in the order given, each in the place of
/// one it had, as `ethic="…"` lines or in the `ethics` list, whichever the save writes.
pub(crate) fn plan_ethics(
    plan: &mut Plan,
    s: &Session,
    country: u32,
    ethics: &[String],
) -> Result<Message, OpError> {
    let edit = plan.edit_country(&s.doc, country)?;
    let old = write_ethics(edit, s, country, ethics)?;
    let names = |keys: &[String]| MessageList::and(keys.iter().map(|key| named(s, key)));
    Ok(Message::new("ops.set_ethics")
        .arg("empire", named_country(&s.graph, country))
        .arg("old", names(&old))
        .arg("new", names(ethics)))
}

/// Write `ethics` over the ones the country has, each in the place of one of them, returning
/// those.
fn write_ethics(
    edit: &mut Edit,
    s: &Session,
    country: u32,
    ethics: &[String],
) -> Result<Vec<String>, OpError> {
    const WHAT: &str = "errors.what.ethic";
    if ethics.is_empty() {
        return Err(OpError::refused(Message::new("errors.op.no_ethics")));
    }
    for ethic in ethics {
        check_text(WHAT, ethic, Form::Bare)?;
    }
    listed_once(WHAT, ethics, String::clone)?;
    let none = || refused_of(&s.graph, "errors.op.no_ethos", country);
    let entity = edit.entity()?.clone();
    let ethos = ethos(&entity, &edit.buf).ok_or_else(none)?;
    let (held, keyed) = held_ethics(ethos, &edit.buf);
    let last = held.last().ok_or_else(none)?.statement;
    if held.len() == ethics.len() && held.iter().all(|held| ethics.contains(&held.key)) {
        return Err(OpError::unchanged(
            Message::new("errors.unchanged.ethics")
                .arg("country", named_country(&s.graph, country)),
        ));
    }
    for (held, ethic) in held.iter().zip(ethics) {
        if held.key != *ethic {
            edit.replace_span(held.value, quoted(ethic));
        }
    }
    for gone in held.iter().skip(ethics.len()) {
        edit.bytes().remove_statement(gone.statement);
    }
    for ethic in ethics.iter().skip(held.len()) {
        let text = match keyed {
            true => format!("{}={}", keys::ETHIC, quoted(ethic)),
            false => quoted(ethic),
        };
        edit.bytes().insert_after(last.end, &text);
    }
    Ok(keys_of(held))
}

pub(crate) fn plan_add_civic(
    plan: &mut Plan,
    s: &Session,
    country: u32,
    civic: &str,
) -> Result<Message, OpError> {
    check_text("errors.what.civic", civic, Form::Bare)?;
    let edit = plan.edit_country(&s.doc, country)?;
    write_civic(edit, s, country, civic)?;
    Ok(Message::new("ops.added_civic")
        .arg("civic", named(s, civic))
        .arg("empire", named_country(&s.graph, country)))
}

/// Write `civic` last among the country's, in a list of its own when it has none.
fn write_civic(edit: &mut Edit, s: &Session, country: u32, civic: &str) -> Result<(), OpError> {
    check_government(edit, s, country)?;
    let civics = &lists::country::CIVICS;
    if text_list::listed(edit, civics)?
        .iter()
        .any(|held| held.key == civic)
    {
        return Err(civic_refused(s, "errors.op.civic_present", country, civic));
    }
    text_list::append(edit, civics, civic)
}

/// Refuse a country without the block that holds its civics.
fn check_government(edit: &Edit, s: &Session, country: u32) -> Result<(), OpError> {
    match government(edit.entity()?, &edit.buf) {
        Some(_) => Ok(()),
        None => Err(refused_of(&s.graph, "errors.op.no_government", country)),
    }
}

/// Write the type, authority and civics `new` names over the ones of the country's
/// `government`, when it has one.
pub(crate) fn write_government(edit: &mut Edit, new: &PreFtlGovernment) -> Result<(), OpError> {
    const WHAT: &str = "errors.what.civic";
    for civic in &new.civics {
        check_text(WHAT, civic, Form::Bare)?;
    }
    listed_once(WHAT, &new.civics, String::clone)?;
    let entity = edit.entity()?.clone();
    let Some(held) = government(&entity, &edit.buf) else {
        return Ok(());
    };
    for (what, key, value) in [
        ("errors.what.government", keys::TYPE, &new.kind),
        ("errors.what.authority", keys::AUTHORITY, &new.authority),
    ] {
        if let Some(value) = value {
            check_text(what, value, Form::Bare)?;
            if held.find(key, &edit.buf).is_some() {
                edit.set_scalar(&[keys::GOVERNMENT, key], quoted(value))?;
            }
        }
    }
    if new.civics.is_empty() || listed(held, keys::CIVICS, &edit.buf) == new.civics {
        return Ok(());
    }
    text_list::write(edit, &lists::country::CIVICS, &new.civics)
}

/// A civic taken out of an empire's `government.civics`, and the list with its last. Where `seat`
/// names the council seat the civic brings, that goes as the game takes it: its row of
/// `council_positions` becomes a tombstone, its id and type leave the government's lists, and the
/// leader who sat there loses its `council_location` and stays with the empire.
pub(crate) fn plan_remove_civic(
    plan: &mut Plan,
    s: &Session,
    country: u32,
    civic: &str,
    seat: Option<&str>,
) -> Result<Message, OpError> {
    check_text("errors.what.civic", civic, Form::Bare)?;
    if let Some(seat) = seat {
        check_text("errors.what.council_seat", seat, Form::Bare)?;
        if standard_seat(seat) {
            return Err(OpError::refused(
                Message::new("errors.op.standard_seat").arg("seat", seat),
            ));
        }
    }
    let doc = &s.doc;
    let edit = country_edit(plan, doc, country)?;
    take_civic(edit, s, country, civic)?;
    let seated = match seat {
        Some(seat) => take_seat(edit, doc, country, seat)?,
        None => None,
    };
    let key = match seated {
        Some(rows) => {
            drop_seats(plan, doc, &rows)?;
            "ops.removed_civic_and_seat"
        }
        None => "ops.removed_civic",
    };
    Ok(Message::new(key)
        .arg("civic", named(s, civic))
        .arg("empire", named_country(&s.graph, country)))
}

/// Take `civic` out of the country's list, and the list with its last, as the game writes the
/// other lists of a government only when they hold something.
fn take_civic(edit: &mut Edit, s: &Session, country: u32, civic: &str) -> Result<(), OpError> {
    check_government(edit, s, country)?;
    match text_list::unlist(edit, &lists::country::CIVICS, civic)? {
        true => Ok(()),
        false => Err(civic_refused(s, "errors.op.civic_absent", country, civic)),
    }
}

/// The refusal `key` says about civic `civic` of country `country`.
fn civic_refused(s: &Session, key: &'static str, country: u32, civic: &str) -> OpError {
    OpError::refused(
        Message::new(key)
            .arg("civic", named(s, civic))
            .arg("country", named_country(&s.graph, country)),
    )
}

/// Take the seat of type `seat` out of the country's lists. Returns the rows of
/// `council_positions` it had, or `None` when the country has no such seat.
fn take_seat(
    edit: &mut Edit,
    doc: &Document,
    country: u32,
    seat: &str,
) -> Result<Option<Vec<u32>>, OpError> {
    let entity = edit.entity()?.clone();
    let Some(government) = government(&entity, &edit.buf) else {
        return Ok(None);
    };
    let mut rows = Vec::new();
    for id in some_ids(government, keys::COUNCIL_POSITIONS, &edit.buf) {
        if let Some(row) = live(doc, Table::CouncilPosition, id)?
            && read::scalar(&row.node, keys::TYPE, row.src) == Some(seat)
            && some_id(&row.node, keys::COUNTRY, row.src) == Some(country)
        {
            rows.push(id);
        }
    }
    let picked = text_list::unlist(edit, &lists::country::PICKED_COUNCIL_TYPES, seat)?;
    unlist(edit, &lists::country::COUNCIL_POSITIONS, &rows)?;
    Ok((picked || !rows.is_empty()).then_some(rows))
}

/// Tombstone each of the council seats `rows`, and take the `council_location` that names it off
/// the leader who sat there, who stays with the empire.
fn drop_seats(plan: &mut Plan, doc: &Document, rows: &[u32]) -> Result<(), OpError> {
    let mut dead = Vec::new();
    for &id in rows {
        let Some(row) = live(doc, Table::CouncilPosition, id)? else {
            continue;
        };
        dead.push((Table::CouncilPosition, id, row.anchor));
        let Some(leader) = some_id(&row.node, keys::LEADER, row.src) else {
            continue;
        };
        let Some(found) = live(doc, Table::Leader, leader)? else {
            continue;
        };
        let seat = found
            .node
            .find(keys::COUNCIL_LOCATION, found.src)
            .filter(|seat| some_id(seat, keys::ID, found.src) == Some(id));
        if let Some(seat) = seat {
            let edit = plan.edit_record(doc, found.anchor)?;
            edit.bytes().remove_statement(seat.span());
        }
    }
    tombstone_all(plan, doc, &dead)
}

/// The name of the ethic or civic `key`, or the key itself without game data.
fn named(s: &Session, key: &str) -> String {
    s.graph.names.get(key).unwrap_or_else(|| key.to_owned())
}
