//! `AddRelic`, `RemoveRelic` and `MoveRelic`: the relics an empire has, in its `relics` list.
//! `last_received_relic` and `last_activated_relic` beside it stay, as they say what the game did.

use crate::format::save::read::technologies::status;
use crate::format::save::write::{lists, text_list};
use crate::message::Message;
use crate::ops::rules::{Form, check_text, named_country, refused_of, type_name};
use crate::ops::{OpError, Plan};
use crate::session::Session;

const WHAT: &str = "errors.what.relic";

/// Put `relic` last among those of `country`.
fn give(plan: &mut Plan, s: &Session, country: u32, relic: &str) -> Result<(), OpError> {
    check_text(WHAT, relic, Form::Bare)?;
    let edit = plan.edit_country(&s.doc, country)?;
    if status(edit.entity()?, &edit.buf).is_none() {
        return Err(refused_of(&s.graph, "errors.op.no_relics", country));
    }
    let held = text_list::listed(edit, &lists::country::RELICS)?;
    if held.iter().any(|held| held.key == relic) {
        return Err(relic_refused(s, "errors.op.relic_held", country, relic));
    }
    text_list::append(edit, &lists::country::RELICS, relic)
}

/// Take `relic` out of those of `country`.
fn take(plan: &mut Plan, s: &Session, country: u32, relic: &str) -> Result<(), OpError> {
    let edit = plan.edit_country(&s.doc, country)?;
    match text_list::unlist(edit, &lists::country::RELICS, relic)? {
        true => Ok(()),
        false => Err(relic_refused(s, "errors.op.relic_not_held", country, relic)),
    }
}

fn relic_refused(s: &Session, key: &'static str, country: u32, relic: &str) -> OpError {
    OpError::refused(
        Message::new(key)
            .arg("country", named_country(&s.graph, country))
            .arg("relic", type_name(&s.graph.names, relic)),
    )
}

pub(crate) fn plan_add(
    plan: &mut Plan,
    s: &Session,
    country: u32,
    relic: &str,
) -> Result<Message, OpError> {
    give(plan, s, country, relic)?;
    Ok(Message::new("ops.added_relic")
        .arg("empire", named_country(&s.graph, country))
        .arg("relic", type_name(&s.graph.names, relic)))
}

pub(crate) fn plan_remove(
    plan: &mut Plan,
    s: &Session,
    country: u32,
    relic: &str,
) -> Result<Message, OpError> {
    take(plan, s, country, relic)?;
    Ok(Message::new("ops.removed_relic")
        .arg("empire", named_country(&s.graph, country))
        .arg("relic", type_name(&s.graph.names, relic)))
}

pub(crate) fn plan_move(
    plan: &mut Plan,
    s: &Session,
    relic: &str,
    from: u32,
    to: u32,
) -> Result<Message, OpError> {
    // Given first, so that a move to the empire that has it is refused.
    give(plan, s, to, relic)?;
    take(plan, s, from, relic)?;
    Ok(Message::new("ops.moved_relic")
        .arg("relic", type_name(&s.graph.names, relic))
        .arg("from", named_country(&s.graph, from))
        .arg("to", named_country(&s.graph, to)))
}
