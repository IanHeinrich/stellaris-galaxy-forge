//! `RemoveTruce` and `SetOverlord`: a truce ended in the relations of both who have it, and a subject
//! freed or given to another overlord under the terms it has.

use crate::cst::Node;
use crate::document::Document;
use crate::format::save::read::diplomacy::{ACTIVE, makes_pacts};
use crate::format::save::read::table_rows::{live, live_where, some_id};
use crate::format::save::write::id_list;
use crate::format::save::write::lists;
use crate::format::save::write::place::{Place, write_key};
use crate::format::save::write::table_rows::{country_edit, tombstone_all};
use crate::keys;
use crate::message::Message;
use crate::ops::rules::{named_country, refused_of};
use crate::ops::{Edit, OpError, Plan};
use crate::overlay::Anchor;
use crate::projections::read;
use crate::session::Session;
use crate::validate::links::Table;

/// The relation block with `other` in the country `edit` holds.
pub(super) fn relation_with(edit: &Edit, other: u32) -> Result<Option<&Node>, OpError> {
    let manager = edit.entity()?.find(keys::RELATIONS_MANAGER, &edit.buf);
    Ok(manager.and_then(|manager| {
        manager
            .find_all(keys::RELATION, &edit.buf)
            .find(|held| some_id(held, keys::COUNTRY, &edit.buf) == Some(other))
    }))
}

/// Take `keys` out of what `country` holds of `other`.
pub(super) fn drop_from_relation(
    plan: &mut Plan,
    doc: &Document,
    country: u32,
    other: u32,
    keys: &[&str],
) -> Result<(), OpError> {
    let edit = country_edit(plan, doc, country)?;
    let Some(relation) = relation_with(edit, other)?.cloned() else {
        return Ok(());
    };
    let spans: Vec<_> = (keys.iter())
        .filter_map(|key| Some(relation.find(key, &edit.buf)?.span()))
        .collect();
    for span in spans {
        edit.bytes().remove_statement(span);
    }
    Ok(())
}

/// Whether `country` holds a truce with `other` that lasts. A relation keeps the id of one that is
/// over, whose row is gone.
fn has_truce(doc: &Document, country: u32, other: u32) -> Result<bool, OpError> {
    let found = live(doc, Table::Country, country)?.ok_or(OpError::UnknownCountry(country))?;
    let truce = (found.node.find(keys::RELATIONS_MANAGER, found.src))
        .and_then(|manager| {
            manager
                .find_all(keys::RELATION, found.src)
                .find(|held| some_id(held, keys::COUNTRY, found.src) == Some(other))
        })
        .and_then(|relation| some_id(relation, keys::TRUCE, found.src));
    match truce {
        Some(truce) => Ok(live(doc, Table::Truce, truce)?.is_some()),
        None => Ok(false),
    }
}

pub(super) fn refused_pair(s: &Session, key: &'static str, country: u32, other: u32) -> OpError {
    OpError::refused(
        Message::new(key)
            .arg("country", named_country(&s.graph, country))
            .arg("other", named_country(&s.graph, other)),
    )
}

pub(crate) fn plan_remove_truce(
    plan: &mut Plan,
    s: &Session,
    country: u32,
    other: u32,
) -> Result<Message, OpError> {
    let doc = &s.doc;
    let lasts = has_truce(doc, country, other)? | has_truce(doc, other, country)?;
    if !lasts || country == other {
        return Err(refused_pair(s, "errors.op.no_truce", country, other));
    }
    // The truce's row stays, as the game leaves one no relation names.
    for (own, with) in [(country, other), (other, country)] {
        drop_from_relation(
            plan,
            doc,
            own,
            with,
            &[keys::TRUCE, keys::FORCED_OPEN_BORDERS],
        )?;
    }
    Ok(Message::new("ops.ended_truce")
        .arg("country", named_country(&s.graph, country))
        .arg("other", named_country(&s.graph, other)))
}

/// The agreement in force that makes `subject` one: its id, where it stands and its overlord.
fn agreement_of(doc: &Document, subject: u32) -> Result<Option<(u32, Anchor, u32)>, OpError> {
    let found = live_where(
        doc,
        Table::Agreement,
        |_| true,
        |row, src| {
            some_id(row, keys::TARGET, src) == Some(subject)
                && read::scalar(row, keys::ACTIVE_STATUS, src) == Some(ACTIVE)
        },
    )?;
    Ok(found.into_iter().find_map(|(id, row)| {
        let overlord = some_id(&row.node, keys::OWNER, row.src)?;
        Some((id, row.anchor, overlord))
    }))
}

/// Refuse `country` as the overlord of `subject` where it could not be one in the game.
fn check_overlord(s: &Session, subject: u32, country: u32) -> Result<(), OpError> {
    let doc = &s.doc;
    let found = live(doc, Table::Country, country)?.ok_or(OpError::UnknownCountry(country))?;
    if country == subject || !makes_pacts(&found.node, found.src) {
        return Err(refused_of(
            &s.graph,
            "errors.op.cannot_be_overlord",
            country,
        ));
    }
    if agreement_of(doc, country)?.is_some() {
        return Err(refused_of(
            &s.graph,
            "errors.op.overlord_is_subject",
            country,
        ));
    }
    Ok(())
}

/// Where a relation says what the two are to each other, the first that is written.
const TIES: [&str; 3] = [keys::ALLIANCE, keys::HOSTILE, keys::CONTACT];

/// Say `key` of what `country` holds of `other`, as one is the other's subject or they are in one
/// federation. Refused where they haven't met.
pub(super) fn bind(
    plan: &mut Plan,
    s: &Session,
    country: u32,
    other: u32,
    key: &str,
) -> Result<(), OpError> {
    let edit = country_edit(plan, &s.doc, country)?;
    let met = relation_with(edit, other)?
        .filter(|relation| read::scalar(relation, keys::COMMUNICATIONS, &edit.buf).is_some())
        .cloned();
    let Some(relation) = met else {
        return Err(refused_pair(s, "errors.op.not_met", country, other));
    };
    if relation.find(key, &edit.buf).is_some() {
        return Ok(());
    }
    let after = (TIES.iter())
        .find_map(|tie| relation.find(tie, &edit.buf))
        .or_else(|| relation.find(keys::COUNTRY, &edit.buf))
        .map(Node::span);
    if let Some(after) = after {
        edit.bytes().insert_after(after.end, &format!("{key}=yes"));
    }
    Ok(())
}

pub(crate) fn plan_set_overlord(
    plan: &mut Plan,
    s: &Session,
    subject: u32,
    overlord: Option<u32>,
) -> Result<Message, OpError> {
    let doc = &s.doc;
    live(doc, Table::Country, subject)?.ok_or(OpError::UnknownCountry(subject))?;
    let Some((agreement, anchor, old)) = agreement_of(doc, subject)? else {
        return Err(refused_of(&s.graph, "errors.op.not_a_subject", subject));
    };
    if overlord == Some(old) {
        return Err(refused_pair(s, "errors.op.is_overlord", old, subject));
    }
    id_list::unlist(
        country_edit(plan, doc, old)?,
        &lists::country::SUBJECTS,
        &[subject],
    )?;
    drop_from_relation(plan, doc, subject, old, &[keys::SUBJECT])?;
    drop_from_relation(plan, doc, old, subject, &[keys::SUBJECT])?;
    let named = Message::new(match overlord {
        Some(_) => "ops.moved_subject",
        None => "ops.freed_subject",
    })
    .arg("subject", named_country(&s.graph, subject))
    .arg("from", named_country(&s.graph, old));
    let Some(new) = overlord else {
        let edit = country_edit(plan, doc, subject)?;
        for key in [keys::OVERLORD, keys::SUBJECT_DATE, keys::LOYALTY] {
            write_key(edit, &[], &Place::last(key), None)?;
        }
        tombstone_all(plan, doc, &[(Table::Agreement, agreement, anchor)])?;
        return Ok(named);
    };
    check_overlord(s, subject, new)?;
    bind(plan, s, subject, new, keys::SUBJECT)?;
    bind(plan, s, new, subject, keys::SUBJECT)?;
    id_list::append(
        country_edit(plan, doc, new)?,
        &lists::country::SUBJECTS,
        &[subject],
    )?;
    let edit = country_edit(plan, doc, subject)?;
    edit.set_scalar(&[keys::OVERLORD], new.to_string())?;
    (plan.edit_record(doc, anchor)?).set_scalar(&[keys::OWNER], new.to_string())?;
    Ok(named.arg("to", named_country(&s.graph, new)))
}
