//! `AddEventTarget` and `RemoveEventTarget`: one top-level `saved_event_target` block, by
//! which the game's events find a planet, a system or a country.

use crate::emit::{Lines, quoted};
use crate::format::save::country_statement;
use crate::format::save::event_targets::{self, EventTarget};
use crate::format::save::write::planet_entry::named_planet;
use crate::format::save::write::restore::Saved;
use crate::keys;
use crate::message::Message;
use crate::ops::rules::{Form, check_text, named, named_country};
use crate::ops::{Emitted, EventTargetOf, Op, OpError, Plan, Planned, SavedTable, Subject};
use crate::session::Session;
use crate::{NULL_ID, as_u32};

pub(crate) fn plan_add(
    plan: &mut Plan,
    s: &Session,
    name: &str,
    target: EventTargetOf,
) -> Result<Planned, OpError> {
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
    Ok(Planned {
        description: Message::new("ops.added_event_target")
            .arg("name", name)
            .arg("target", shown),
        inverse: Op::RemoveEventTarget {
            name: name.to_owned(),
        },
    })
}

pub(crate) fn plan_remove(plan: &mut Plan, s: &Session, name: &str) -> Result<Planned, OpError> {
    let (anchor, EventTarget { target, .. }) = event_targets::find(&s.doc, name)
        .ok_or_else(|| OpError::UnknownEventTarget(name.to_owned()))?;
    if !anchor.is_inserted() {
        return Err(OpError::unchanged(
            Message::new("errors.unchanged.event_target_not_added").arg("name", name),
        ));
    }
    let subject = Subject::Record(anchor);
    let target = target.ok_or_else(|| {
        subject.parse_error(0, "the target is neither a planet, a system nor a country")
    })?;
    plan.erase(&s.doc, subject, anchor)?;
    Ok(Planned {
        description: Message::new("ops.removed_event_target").arg("name", name),
        inverse: Op::AddEventTarget {
            name: name.to_owned(),
            target,
        },
    })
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
/// as one left by a leader who died, else a new one. `saved` keeps what stood there.
pub(crate) fn name_leader(
    plan: &mut Plan,
    s: &Session,
    saved: &mut Saved,
    name: &str,
    leader: u32,
) -> Result<(), OpError> {
    let doc = &s.doc;
    let held = event_targets::find(doc, name).map(|(anchor, _)| anchor);
    let statements = event_targets::statements(doc);
    let place = statements.iter().position(|&anchor| Some(anchor) == held);
    let place = as_u32(place.unwrap_or(statements.len()));
    let Some(anchor) = held else {
        saved.absent(SavedTable::EventTarget, place);
        write_new(plan, s, name, keys::LEADER, leader);
        return Ok(());
    };
    saved.keep(doc, SavedTable::EventTarget, place, anchor)?;
    let edit = plan.edit_record(doc, anchor)?;
    edit.set_scalar(&[keys::TYPE], keys::LEADER)?;
    edit.set_scalar(&[keys::ID], leader.to_string())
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
