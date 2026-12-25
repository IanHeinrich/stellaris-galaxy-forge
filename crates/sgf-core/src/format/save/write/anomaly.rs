//! A save planet's anomaly: `anomaly="<category>"` after its `planet_orbitals`, where
//! Stellaris 4.x writes it, and the planet in the `events.anomalies` of each country that
//! has found it. The game lists an anomaly for a country only when that country's survey
//! turns it up, so one added to a planet the player has surveyed is listed for the player
//! here; on a planet the player has not surveyed, the survey lists it.

use crate::Span;
use crate::cst::Node;
use crate::emit::inline;
use crate::emit::quoted;
use crate::emit::system::anomalies_list;
use crate::format;
use crate::format::save::entity;
use crate::format::save::write::id_list::{Emptied, append_in, unlist_in};
use crate::format::save::write::place::{self, insert_key};
use crate::format::save::write::planet_entry::{PlanetEntry, named_planet};
use crate::format::save::write::precursor_marks;
use crate::format::save::write::surveys;
use crate::keys;
use crate::message::Message;
use crate::ops::rules::{Form, check_text, listed};
use crate::ops::{Edit, Op, OpError, Plan, Planned, Subject};
use crate::projections::read;
use crate::session::Session;

/// A save planet's anomaly, `anomaly="<category>"` written after its `planet_orbitals` as given.
/// Without `found_by`, the planet also goes last in the player's `events.anomalies` when the player
/// has surveyed it, because the game lists an anomaly only when a survey turns it up; with it, in
/// the lists of those countries, each once.
pub(crate) fn plan_add(
    plan: &mut Plan,
    s: &Session,
    id: u32,
    category: &str,
    found_by: Option<&[u32]>,
) -> Result<Planned, OpError> {
    check_text("errors.what.anomaly_category", category, Form::Bare)?;
    let (node, src, system) = planet(s, id)?;
    if let Some(held) = anomaly_on(&node, src) {
        return Err(OpError::AnomalyPresent(id, held.to_owned()));
    }
    let finders = match found_by {
        Some(countries) => countries.iter().fold(Vec::new(), |mut once, &country| {
            if !once.contains(&country) {
                once.push(country);
            }
            once
        }),
        None => match s.graph.player_country {
            Some(player) if surveyed(s, &node, src, id, player)? => vec![player],
            _ => Vec::new(),
        },
    };
    let listed = s.doc.anomaly_finders(id);

    let edit = plan.edit_planet(&s.doc, id, system)?;
    write_key(edit, category)?;
    for &country in finders.iter().filter(|c| !listed.contains(c)) {
        list(plan.edit_country(&s.doc, country)?, id)?;
    }

    let added = Message::new("ops.added_anomaly")
        .arg("anomaly", category)
        .arg("planet", named_planet(s, id)?);
    let description = match finders.as_slice() {
        [] => added,
        countries => Message::new("ops.found_by")
            .arg("edit", added)
            .arg("empires", country_names(countries)),
    };
    Ok(Planned {
        description,
        inverse: Op::RemoveAnomaly { body: id },
    })
}

pub(crate) fn plan_remove(plan: &mut Plan, s: &Session, id: u32) -> Result<Planned, OpError> {
    let finders = s.doc.anomaly_finders(id);
    let category = take_off(plan, s, id, &finders)?;
    precursor_marks::forget_found(plan, &s.doc, id);
    Ok(Planned {
        description: Message::new("ops.removed_anomaly")
            .arg("anomaly", &category)
            .arg("planet", named_planet(s, id)?),
        inverse: Op::AddAnomaly {
            body: id,
            category,
            found_by: Some(finders),
        },
    })
}

/// Take planet `id`'s anomaly off it, and the planet out of the `events.anomalies` of
/// `finders`; the category it held.
pub(crate) fn take_off(
    plan: &mut Plan,
    s: &Session,
    id: u32,
    finders: &[u32],
) -> Result<String, OpError> {
    let (node, src, system) = planet(s, id)?;
    let category = read::scalar(&node, keys::ANOMALY, src)
        .ok_or(OpError::AnomalyAbsent(id))?
        .to_owned();
    let edit = plan.edit_planet(&s.doc, id, system)?;
    let keys: Vec<Span> = edit
        .entity()?
        .find_all(keys::ANOMALY, &edit.buf)
        .map(Node::span)
        .collect();
    for span in keys {
        edit.bytes().remove_lines(span);
    }
    for &country in finders {
        unlist(plan.edit_country(&s.doc, country)?, id)?;
    }
    Ok(category)
}

/// The category of the anomaly on the planet whose entity is `node`, which refuses another.
pub(crate) fn anomaly_on<'s>(node: &Node, src: &'s [u8]) -> Option<&'s str> {
    read::scalar(node, keys::ANOMALY, src)
}

/// The planet `id`'s entity and system, once the save is known to be 4.x. A star takes an
/// anomaly as any other body does: the game places some categories only on stars.
fn planet(s: &Session, id: u32) -> Result<(Node, &[u8], u32), OpError> {
    let PlanetEntry { node, src, system } = PlanetEntry::open(s, id)?;
    Ok((node, src, system))
}

/// "empire 0", or "empires 0 and 16777218".
fn country_names(countries: &[u32]) -> Message {
    let ids: Vec<String> = countries.iter().map(u32::to_string).collect();
    Message::new("ops.empires")
        .count(ids.len())
        .arg("ids", listed(ids).unwrap_or_else(|| String::new().into()))
}

/// Whether country `country` has surveyed planet `id`, whose entity is `node`: the planet
/// names it as `surveyed_by`, which holds the first to survey it, or the country lists the
/// planet among its `surveyed_deposit_holders`, which holds every planet it has surveyed.
fn surveyed(s: &Session, node: &Node, src: &[u8], id: u32, country: u32) -> Result<bool, OpError> {
    if read::scalar_u32(node, keys::SURVEYED_BY, src) == Some(country) {
        return Ok(true);
    }
    let subject = Subject::Country(country);
    let anchor = format::of(s.doc.kind()).statement(&s.doc, subject)?;
    let (entity, buf) = entity(&s.doc, subject, anchor)?;
    Ok(surveys::holds(&entity, buf, id))
}

/// Write `anomaly="<category>"` where the game does.
fn write_key(edit: &mut Edit, category: &str) -> Result<(), OpError> {
    let text = format!("{}={}", keys::ANOMALY, quoted(category));
    insert_key(edit, &[], &place::planet::ANOMALY, |_| text)
}

/// Put planet `id` last in the country's `events.anomalies`, writing the list where the
/// game does when the country has none.
fn list(edit: &mut Edit, id: u32) -> Result<(), OpError> {
    let entity = edit.entity()?;
    let events = entity
        .find(keys::EVENTS, &edit.buf)
        .ok_or_else(|| edit.parse_error(entity.span().start, "the country has no events"))?;
    if events.scalar_span().is_some() {
        return Err(edit.parse_error(events.span().start, "events is not a block"));
    }
    let Some(anomalies) = events.find(keys::ANOMALIES, &edit.buf) else {
        let text = |indent: &[u8]| inline(indent, &anomalies_list(indent, &[id]));
        return insert_key(edit, &[keys::EVENTS], &place::country::ANOMALIES, text);
    };
    let anomalies = anomalies.clone();
    append_in(edit, &anomalies, keys::ANOMALIES, &[id])
}

/// Take planet `id` out of the country's `events.anomalies`, and the list with it when
/// nothing else is left in it, as the game writes no empty one.
pub(crate) fn unlist(edit: &mut Edit, id: u32) -> Result<(), OpError> {
    let anomalies = edit
        .entity()?
        .find(keys::EVENTS, &edit.buf)
        .and_then(|events| events.find(keys::ANOMALIES, &edit.buf))
        .cloned();
    if let Some(anomalies) = anomalies {
        unlist_in(edit, &anomalies, &[id], Emptied::Drop);
    }
    Ok(())
}
