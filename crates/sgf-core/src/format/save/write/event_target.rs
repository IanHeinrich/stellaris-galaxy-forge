//! `AddEventTarget`: one top-level `saved_event_target` block, by which the game's events find a
//! planet, a system or a country.

use std::collections::{BTreeMap, BTreeSet};

use crate::NULL_ID;
use crate::document::Document;
use crate::emit::{Lines, quoted};
use crate::format::save::country_statement;
use crate::format::save::event_targets;
use crate::format::save::write::planet_entry::named_planet;
use crate::keys;
use crate::message::Message;
use crate::ops::rules::{Form, check_text, named, named_country};
use crate::ops::{Emitted, EventTargetOf, OpError, Plan, Subject};
use crate::overlay::Anchor;
use crate::session::Session;

pub(crate) fn plan_add(
    plan: &mut Plan,
    s: &Session,
    name: &str,
    target: EventTargetOf,
) -> Result<Message, OpError> {
    check_text("errors.what.event_target_name", name, Form::Bare)?;
    if event_targets::find(&s.doc, name).is_some() {
        return Err(OpError::unchanged(
            Message::new("errors.unchanged.event_target_saved").arg("name", name),
        ));
    }
    let shown = target_named(s, target)?;
    let (kind, id) = match target {
        EventTargetOf::Body { body } => (keys::PLANET, body),
        EventTargetOf::System { system } => (keys::GALACTIC_OBJECT, system),
        EventTargetOf::Country { country } => (keys::COUNTRY, country),
    };
    write_new(plan, s, name, kind, id);
    Ok(Message::new("ops.added_event_target")
        .arg("name", name)
        .arg("target", shown))
}

/// What a description calls what `target` names, refused when the save does not hold it.
pub(crate) fn target_named(s: &Session, target: EventTargetOf) -> Result<Message, OpError> {
    match target {
        EventTargetOf::Body { body } => named_planet(s, body),
        EventTargetOf::System { system } => match s.graph.systems.contains_key(&system) {
            true => Ok(named(&s.graph, system)),
            false => Err(OpError::UnknownSystem(system)),
        },
        EventTargetOf::Country { country } => {
            country_statement(&s.doc, country)?;
            Ok(named_country(&s.graph, country))
        }
    }
}

/// Have target `name` name leader `leader`: the block of that name when the save has one, such
/// as one left by a leader who died, else a new one.
pub(crate) fn name_leader(
    plan: &mut Plan,
    s: &Session,
    name: &str,
    leader: u32,
) -> Result<(), OpError> {
    let doc = &s.doc;
    let Some((anchor, _)) = event_targets::find(doc, name) else {
        write_new(plan, s, name, keys::LEADER, leader);
        return Ok(());
    };
    let edit = plan.edit_record(doc, anchor)?;
    edit.set_scalar(&[keys::TYPE], keys::LEADER)?;
    edit.set_scalar(&[keys::ID], leader.to_string())
}

/// Each target an op added, with its statement: the only ones that can name a body or a system an
/// op added.
fn added(doc: &Document) -> impl Iterator<Item = (Anchor, EventTargetOf)> {
    let targets = event_targets::targets(doc).into_iter();
    targets
        .filter(|(anchor, _)| anchor.is_inserted())
        .filter_map(|(anchor, held)| Some((anchor, held.target?)))
}

/// Take out the targets naming one of `bodies`, added bodies that are going.
pub(crate) fn forget_bodies(
    plan: &mut Plan,
    doc: &Document,
    bodies: &[u32],
) -> Result<(), OpError> {
    for (anchor, target) in added(doc) {
        if matches!(target, EventTargetOf::Body { body } if bodies.contains(&body)) {
            plan.erase(doc, Subject::Record(anchor), anchor)?;
        }
    }
    Ok(())
}

/// Take out the targets naming one of `removed`, added systems that are going, and have those
/// naming one of `renumber` name its new id.
pub(crate) fn renumber(
    plan: &mut Plan,
    doc: &Document,
    removed: &BTreeSet<u32>,
    renumber: &BTreeMap<u32, u32>,
) -> Result<(), OpError> {
    for (anchor, target) in added(doc) {
        let EventTargetOf::System { system } = target else {
            continue;
        };
        if removed.contains(&system) {
            plan.erase(doc, Subject::Record(anchor), anchor)?;
        } else if let Some(new) = renumber.get(&system) {
            let edit = plan.edit_record(doc, anchor)?;
            edit.set_scalar(&[keys::ID], new.to_string())?;
        }
    }
    Ok(())
}

/// A new block for target `name`, the entity `id` of the kind the save calls `kind`.
fn write_new(plan: &mut Plan, s: &Session, name: &str, kind: &str, id: u32) {
    let (at, indent) = event_targets::insert_at(&s.doc);
    let mut w = Lines::new(&indent);
    w.open(0, keys::SAVED_EVENT_TARGET);
    w.pair(1, keys::TYPE, kind);
    w.pair(1, keys::ID, &id.to_string());
    w.pair(1, keys::OPENER_ID, &NULL_ID.to_string());
    w.pair(1, keys::NAME, &quoted(name));
    w.close(0);
    plan.emit(Emitted::Record, at, w.into_bytes());
}
