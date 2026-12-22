//! A country's `visited_objects`, the systems it has visited, in the order it did. On load
//! the game, seen on 4.6.2 only, rebuilds from it what the country knows of the map:
//! `terra_incognita`, `intel_level` and `highest_intel_level`, which nothing here writes.

use std::collections::{BTreeMap, BTreeSet};

use crate::document::Document;
use crate::format::save::write::id_list::{Emptied, append, items, unlist, unlist_in};
use crate::format::save::write::place;
use crate::format::save::write::shared::{live_country, rewritten_countries};
use crate::keys;
use crate::message::{Message, MessageArg};
use crate::ops::rules::{named, named_country, systems as count_systems};
use crate::ops::{Op, OpError, Plan, Planned};
use crate::session::Session;

pub(crate) fn plan_add(
    plan: &mut Plan,
    s: &Session,
    country: u32,
    system: u32,
) -> Result<Planned, OpError> {
    let named = named(&s.graph, system);
    if add(plan, s, country, &[system])?.is_empty() {
        return Err(unchanged(s, country, named));
    }
    Ok(Planned {
        description: revealed(s, country, named),
        inverse: Op::RemoveVisitedSystem { country, system },
    })
}

pub(crate) fn plan_add_many(
    plan: &mut Plan,
    s: &Session,
    country: u32,
    systems: &[u32],
) -> Result<Planned, OpError> {
    if systems.is_empty() {
        return Err(OpError::NoEntries);
    }
    let new = add(plan, s, country, systems)?;
    if new.is_empty() {
        return Err(unchanged(s, country, count_systems(systems.len())));
    }
    let description = revealed(s, country, count_systems(new.len()));
    Ok(Planned {
        inverse: Op::Batch {
            description: Message::new("ops.undid").arg("edit", description.clone()),
            ops: new
                .into_iter()
                .rev()
                .map(|system| Op::RemoveVisitedSystem { country, system })
                .collect(),
        },
        description,
    })
}

pub(crate) fn plan_remove(
    plan: &mut Plan,
    s: &Session,
    country: u32,
    system: u32,
) -> Result<Planned, OpError> {
    let edit = live_country(plan, &s.doc, country)?;
    let gone = unlist(edit, keys::VISITED_OBJECTS, &[system], Emptied::Drop)?;
    let message = match gone {
        0 => Message::new("errors.unchanged.not_visited"),
        _ => Message::new("ops.hid"),
    }
    .arg("system", named(&s.graph, system))
    .arg("empire", named_country(&s.graph, country));
    if gone == 0 {
        return Err(OpError::unchanged(message));
    }
    Ok(Planned {
        description: message,
        inverse: Op::AddVisitedSystem { country, system },
    })
}

fn revealed(s: &Session, country: u32, system: impl Into<MessageArg>) -> Message {
    Message::new("ops.revealed")
        .arg("system", system)
        .arg("empire", named_country(&s.graph, country))
}

fn unchanged(s: &Session, country: u32, system: impl Into<MessageArg>) -> OpError {
    OpError::unchanged(
        Message::new("errors.unchanged.visited")
            .arg("empire", named_country(&s.graph, country))
            .arg("system", system),
    )
}

/// Put `systems` last in the country's `visited_objects`, in the order given. Those that went
/// in: not those it lists already.
fn add(plan: &mut Plan, s: &Session, country: u32, systems: &[u32]) -> Result<Vec<u32>, OpError> {
    if let Some(&id) = systems.iter().find(|id| !s.graph.systems.contains_key(id)) {
        return Err(OpError::UnknownSystem(id));
    }
    let edit = live_country(plan, &s.doc, country)?;
    let mut held: BTreeSet<u32> = edit
        .entity()?
        .find(keys::VISITED_OBJECTS, &edit.buf)
        .map(|block| items(edit, block))
        .into_iter()
        .flatten()
        .map(|(id, _)| id)
        .collect();
    let new: Vec<u32> = systems
        .iter()
        .copied()
        .filter(|&id| held.insert(id))
        .collect();
    append(edit, &place::country::VISITED_OBJECTS, &new)?;
    Ok(new)
}

/// Take `removed`, added systems that are going, out of the `visited_objects` of every
/// country an op has rewritten, and name each of `renumber` by its new id.
pub(crate) fn renumber(
    plan: &mut Plan,
    doc: &Document,
    removed: &BTreeSet<u32>,
    renumber: &BTreeMap<u32, u32>,
) -> Result<(), OpError> {
    let gone: Vec<u32> = removed.iter().copied().collect();
    for country in rewritten_countries(doc) {
        let edit = plan.edit_country(doc, country)?;
        let Some(block) = edit
            .entity()?
            .find(keys::VISITED_OBJECTS, &edit.buf)
            .cloned()
        else {
            continue;
        };
        unlist_in(edit, &block, &gone, Emptied::Drop);
        for (id, span) in items(edit, &block) {
            if let Some(new) = renumber.get(&id) {
                edit.replace_span(span, new.to_string());
            }
        }
    }
    Ok(())
}
