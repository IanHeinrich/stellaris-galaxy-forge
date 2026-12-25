//! `SetEmpireEthics`, `AddCivic` and `RemoveCivic`: what an empire believes and the civics of
//! its government. A civic can bring a council seat, which goes with it.

use crate::Span;
use crate::cst::Node;
use crate::document::Document;
use crate::emit::{Lines, inline, quoted};
use crate::format::save::write::id_list::{Emptied, unlist_in};
use crate::format::save::write::place::{Place, insert_key};
use crate::format::save::write::restore::{
    Saved, country_edit, exact_inverse, live, tombstone_all,
};
use crate::format::save::write::teardown::{some_id, some_ids};
use crate::keys;
use crate::message::{Message, MessageList};
use crate::ops::rules::modifiers::listed_once;
use crate::ops::rules::{Form, check_text, named_country};
use crate::ops::{Edit, Op, OpError, Plan, Planned, PreFtlGovernment, SavedTable};
use crate::projections::read;
use crate::session::Session;
use crate::views::government::standard_seat;

/// Between the government's `authority` and its `origin`, as the game writes them.
const CIVICS: Place = Place {
    key: keys::CIVICS,
    after: &[keys::AUTHORITY, keys::TYPE],
    before: &[keys::ORIGIN],
    last: true,
};

/// The `ethos` of the country `entity` where it is a block.
fn ethos<'n>(entity: &'n Node, src: &[u8]) -> Option<&'n Node> {
    block(entity, keys::ETHOS, src)
}

/// The `government` of the country `entity` where it is a block.
pub(crate) fn government<'n>(entity: &'n Node, src: &[u8]) -> Option<&'n Node> {
    block(entity, keys::GOVERNMENT, src)
}

fn block<'n>(node: &'n Node, key: &str, src: &[u8]) -> Option<&'n Node> {
    node.find(key, src)
        .filter(|block| block.scalar_span().is_none())
}

/// A key a list or a repeated line holds.
struct Held {
    /// The whole statement, `ethic="…"` or the bare `"…"` of a list.
    statement: Span,
    /// The key as written, in its quotes.
    value: Span,
    key: String,
}

fn held<'n>(statements: impl Iterator<Item = &'n Node>, src: &[u8]) -> Vec<Held> {
    statements
        .filter_map(|statement| {
            Some(Held {
                statement: statement.span(),
                value: statement.scalar_span()?,
                key: statement.scalar_str(src)?.to_owned(),
            })
        })
        .collect()
}

/// The keys of the list block `list`.
fn items(list: &Node, src: &[u8]) -> Vec<Held> {
    held(
        list.children().iter().filter(|item| item.key.is_none()),
        src,
    )
}

/// The ethics `ethos` holds, and whether each is a line of its own key: `ethic="…"` lines up to
/// 4.4, the items of an `ethics` list from 4.5.
fn held_ethics(ethos: &Node, src: &[u8]) -> (Vec<Held>, bool) {
    match block(ethos, keys::ETHICS, src) {
        Some(list) => (items(list, src), false),
        None => (held(ethos.find_all(keys::ETHIC, src), src), true),
    }
}

fn keys_of(held: Vec<Held>) -> Vec<String> {
    held.into_iter().map(|held| held.key).collect()
}

/// The ethics of the country `entity`, in file order; `None` for one with no ethos.
pub(crate) fn ethics(entity: &Node, src: &[u8]) -> Option<Vec<String>> {
    Some(keys_of(held_ethics(ethos(entity, src)?, src).0))
}

/// The keys of the list `key` of `node`, in file order.
pub(crate) fn listed(node: &Node, key: &str, src: &[u8]) -> Vec<String> {
    block(node, key, src).map_or_else(Vec::new, |list| keys_of(items(list, src)))
}

/// What an empire believes: the whole set of its `ethos`, in the order given, each in the place of
/// one it had, as `ethic="…"` lines or in the `ethics` list, whichever the save writes.
pub(crate) fn plan_ethics(
    plan: &mut Plan,
    s: &Session,
    country: u32,
    ethics: &[String],
) -> Result<Planned, OpError> {
    let edit = plan.edit_country(&s.doc, country)?;
    let old = write_ethics(edit, country, ethics)?;
    let names = |keys: &[String]| MessageList::and(keys.iter().map(|key| named(s, key)));
    let description = Message::new("ops.set_ethics")
        .arg("empire", named_country(&s.graph, country))
        .arg("old", names(&old))
        .arg("new", names(ethics));
    let same = Op::SetEmpireEthics {
        country,
        ethics: old.clone(),
    };
    let inverse = exact_inverse(
        &s.doc,
        edit,
        (SavedTable::Country, country),
        &description,
        same,
        |edit| write_ethics(edit, country, &old).map(drop),
    )?;
    Ok(Planned {
        description,
        inverse,
    })
}

/// Write `ethics` over the ones the country has, each in the place of one of them, returning
/// those.
fn write_ethics(edit: &mut Edit, country: u32, ethics: &[String]) -> Result<Vec<String>, OpError> {
    const WHAT: &str = "errors.what.ethic";
    if ethics.is_empty() {
        return Err(OpError::NoEthics);
    }
    for ethic in ethics {
        check_text(WHAT, ethic, Form::Bare)?;
    }
    listed_once(WHAT, ethics, String::clone)?;
    let none = || OpError::NoEthos(country);
    let entity = edit.entity()?.clone();
    let ethos = ethos(&entity, &edit.buf).ok_or_else(none)?;
    let (held, keyed) = held_ethics(ethos, &edit.buf);
    let last = held.last().ok_or_else(none)?.statement;
    if held.len() == ethics.len() && held.iter().all(|held| ethics.contains(&held.key)) {
        return Err(OpError::unchanged(
            Message::new("errors.unchanged.ethics").arg("country", country.to_string()),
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
) -> Result<Planned, OpError> {
    check_text("errors.what.civic", civic, Form::Bare)?;
    let edit = plan.edit_country(&s.doc, country)?;
    write_civic(edit, country, civic)?;
    let description = Message::new("ops.added_civic")
        .arg("civic", named(s, civic))
        .arg("empire", named_country(&s.graph, country));
    let same = Op::RemoveCivic {
        country,
        civic: civic.to_owned(),
        seat: None,
    };
    let inverse = exact_inverse(
        &s.doc,
        edit,
        (SavedTable::Country, country),
        &description,
        same,
        |edit| take_civic(edit, country, civic),
    )?;
    Ok(Planned {
        description,
        inverse,
    })
}

/// Write `civic` last among the country's, in a list of its own when it has none.
fn write_civic(edit: &mut Edit, country: u32, civic: &str) -> Result<(), OpError> {
    let entity = edit.entity()?.clone();
    let government = government(&entity, &edit.buf).ok_or(OpError::NoGovernment(country))?;
    let list = block(government, keys::CIVICS, &edit.buf);
    let held = list.map_or_else(Vec::new, |list| items(list, &edit.buf));
    if held.iter().any(|held| held.key == civic) {
        return Err(OpError::CivicPresent(country, civic.to_owned()));
    }
    let text = quoted(civic);
    match (held.last(), list) {
        (Some(last), _) => edit.bytes().insert_after(last.statement.end, &text),
        (None, Some(list)) => {
            let span = list.span();
            let whole = civics_statement(&edit.indent(span.start), &[&text]);
            edit.bytes().replace_statement(span, &whole);
        }
        (None, None) => insert_key(edit, &[keys::GOVERNMENT], &CIVICS, |indent| {
            civics_statement(indent, &[&text])
        })?,
    }
    Ok(())
}

/// A `civics` list of the quoted `items`, as a statement whose first line takes `indent` from
/// the line it is written on.
fn civics_statement<T: AsRef<str>>(indent: &[u8], items: &[T]) -> String {
    let mut lines = Lines::new(indent);
    lines.open(0, keys::CIVICS);
    for item in items {
        lines.line(1, item.as_ref());
    }
    lines.close(0);
    inline(indent, &lines.into_bytes())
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
    let items: Vec<String> = new.civics.iter().map(|civic| quoted(civic)).collect();
    match held.find(keys::CIVICS, &edit.buf).map(Node::span) {
        Some(span) => {
            let whole = civics_statement(&edit.indent(span.start), &items);
            edit.bytes().replace_statement(span, &whole);
        }
        None => insert_key(edit, &[keys::GOVERNMENT], &CIVICS, |indent| {
            civics_statement(indent, &items)
        })?,
    }
    Ok(())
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
) -> Result<Planned, OpError> {
    check_text("errors.what.civic", civic, Form::Bare)?;
    if let Some(seat) = seat {
        check_text("errors.what.council_seat", seat, Form::Bare)?;
        if standard_seat(seat) {
            return Err(OpError::StandardSeat(seat.to_owned()));
        }
    }
    let doc = &s.doc;
    let mut saved = Saved::default();
    let edit = country_edit(plan, doc, &mut saved, country)?;
    take_civic(edit, country, civic)?;
    let seated = match seat {
        Some(seat) => take_seat(edit, doc, country, seat)?,
        None => None,
    };
    let key = match seated {
        Some(_) => "ops.removed_civic_and_seat",
        None => "ops.removed_civic",
    };
    let description = Message::new(key)
        .arg("civic", named(s, civic))
        .arg("empire", named_country(&s.graph, country));
    if let Some(rows) = seated {
        drop_seats(plan, doc, &mut saved, &rows)?;
        return Ok(Planned {
            inverse: saved.undoing(&description),
            description,
        });
    }
    let same = Op::AddCivic {
        country,
        civic: civic.to_owned(),
    };
    let inverse = exact_inverse(
        doc,
        edit,
        (SavedTable::Country, country),
        &description,
        same,
        |edit| write_civic(edit, country, civic),
    )?;
    Ok(Planned {
        description,
        inverse,
    })
}

/// Take `civic` out of the country's list, and the list with its last, as the game writes the
/// other lists of a government only when they hold something.
fn take_civic(edit: &mut Edit, country: u32, civic: &str) -> Result<(), OpError> {
    let entity = edit.entity()?.clone();
    let government = government(&entity, &edit.buf).ok_or(OpError::NoGovernment(country))?;
    match take_text(edit, government, keys::CIVICS, civic) {
        true => Ok(()),
        false => Err(OpError::CivicAbsent(country, civic.to_owned())),
    }
}

/// Take every `text` out of the list `key` of `node`, and the list with its last item. Returns
/// whether it held one.
fn take_text(edit: &mut Edit, node: &Node, key: &str, text: &str) -> bool {
    let Some(list) = block(node, key, &edit.buf) else {
        return false;
    };
    let gone: Vec<Span> = items(list, &edit.buf)
        .into_iter()
        .filter(|held| held.key == text)
        .map(|held| held.statement)
        .collect();
    if gone.is_empty() {
        return false;
    }
    if gone.len() == list.children().len() {
        edit.bytes().remove_statement(list.span());
        return true;
    }
    for span in gone {
        edit.bytes().remove_statement(span);
    }
    true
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
        if let Some(row) = live(doc, SavedTable::CouncilPosition, id)?
            && read::scalar(&row.node, keys::TYPE, row.src) == Some(seat)
            && some_id(&row.node, keys::COUNTRY, row.src) == Some(country)
        {
            rows.push(id);
        }
    }
    let picked = take_text(edit, government, keys::PICKED_COUNCIL_TYPES, seat);
    if let Some(list) = block(government, keys::COUNCIL_POSITIONS, &edit.buf) {
        unlist_in(edit, list, &rows, Emptied::Drop);
    }
    Ok((picked || !rows.is_empty()).then_some(rows))
}

/// Tombstone each of the council seats `rows`, and take the `council_location` that names it off
/// the leader who sat there, who stays with the empire.
fn drop_seats(
    plan: &mut Plan,
    doc: &Document,
    saved: &mut Saved,
    rows: &[u32],
) -> Result<(), OpError> {
    let mut dead = Vec::new();
    for &id in rows {
        let Some(row) = live(doc, SavedTable::CouncilPosition, id)? else {
            continue;
        };
        dead.push((SavedTable::CouncilPosition, id, row.anchor));
        let Some(leader) = some_id(&row.node, keys::LEADER, row.src) else {
            continue;
        };
        let Some(found) = live(doc, SavedTable::Leader, leader)? else {
            continue;
        };
        let seat = found
            .node
            .find(keys::COUNCIL_LOCATION, found.src)
            .filter(|seat| some_id(seat, keys::ID, found.src) == Some(id));
        if let Some(seat) = seat {
            saved.keep(doc, SavedTable::Leader, leader, found.anchor)?;
            let edit = plan.edit_record(doc, found.anchor)?;
            edit.bytes().remove_statement(seat.span());
        }
    }
    tombstone_all(plan, doc, saved, &dead)
}

/// The name of the ethic or civic `key`, or the key itself without game data.
fn named(s: &Session, key: &str) -> String {
    s.graph.names.get(key).unwrap_or_else(|| key.to_owned())
}
