//! `AddToFederation`, `RemoveFromFederation` and `SetFederationPresident`: who is in a federation
//! and who leads it. Its laws, level and cohesion stay as they are.

use crate::cst::Node;
use crate::document::Document;
use crate::format::save::read::diplomacy::{is_fallen, makes_pacts};
use crate::format::save::read::table_rows::{Found, live, some_id, some_ids};
use crate::format::save::write::empires::diplomacy::{bind, drop_from_relation, refused_pair};
use crate::format::save::write::id_list;
use crate::format::save::write::lists;
use crate::format::save::write::place::{Place, write_key};
use crate::format::save::write::table_rows::country_edit;
use crate::keys;
use crate::message::Message;
use crate::ops::rules::{named_country, refused_of};
use crate::ops::{OpError, Plan, Subject};
use crate::session::Session;
use crate::validate::links::Table;

/// Where a country says which federation it is in.
const FEDERATION: Place = Place {
    key: keys::FEDERATION,
    after: &[keys::POLICY_FLAGS],
    before: &[
        keys::OVERLORD,
        keys::SUBJECTS,
        keys::STARTING_SYSTEM,
        keys::OWNED_LEADERS,
    ],
};

/// The fewest members the game keeps a federation for.
const FEWEST: usize = 2;

fn federation_row(doc: &Document, federation: u32) -> Result<Found<'_>, OpError> {
    live(doc, Table::Federation, federation)?.ok_or_else(|| {
        OpError::not_found(
            Message::new("errors.op.unknown_federation").arg("federation", federation.to_string()),
        )
    })
}

/// Refuse `country` unless it is a member of the federation `row` holds.
fn check_member(s: &Session, row: &Found<'_>, country: u32) -> Result<Vec<u32>, OpError> {
    let members = some_ids(&row.node, keys::MEMBERS, row.src);
    if members.contains(&country) {
        return Ok(members);
    }
    Err(refused_of(&s.graph, "errors.op.not_a_member", country))
}

/// Refuse a fallen empire, awake or not: its armies stand on the planets of its fellow members and
/// theirs on its own, and the game deletes them on load once the two are no allies.
fn check_leaver(s: &Session, country: u32) -> Result<(), OpError> {
    let found = live(&s.doc, Table::Country, country)?.ok_or(OpError::UnknownCountry(country))?;
    if is_fallen(&found.node, found.src) {
        return Err(refused_of(&s.graph, "errors.op.fallen_member", country));
    }
    Ok(())
}

/// Take what `key` says out of `country`.
fn drop_key(
    plan: &mut Plan,
    doc: &Document,
    country: u32,
    key: &'static str,
) -> Result<(), OpError> {
    write_key(
        country_edit(plan, doc, country)?,
        &[],
        &Place::last(key),
        None,
    )
}

pub(crate) fn plan_remove(
    plan: &mut Plan,
    s: &Session,
    federation: u32,
    country: u32,
) -> Result<Message, OpError> {
    let doc = &s.doc;
    let row = federation_row(doc, federation)?;
    let members = check_member(s, &row, country)?;
    check_leaver(s, country)?;
    if some_id(&row.node, keys::LEADER, row.src) == Some(country) {
        return Err(refused_of(&s.graph, "errors.op.is_president", country));
    }
    if members.len() <= FEWEST {
        return Err(refused_of(&s.graph, "errors.op.last_members", country));
    }
    id_list::unlist(
        plan.edit_record(doc, row.anchor)?,
        &lists::other::MEMBERS,
        &[country],
    )?;
    drop_key(plan, doc, country, keys::FEDERATION)?;
    for &member in members.iter().filter(|&&member| member != country) {
        drop_from_relation(plan, doc, country, member, &[keys::ALLIANCE])?;
        drop_from_relation(plan, doc, member, country, &[keys::ALLIANCE])?;
    }
    Ok(Message::new("ops.left_federation").arg("country", named_country(&s.graph, country)))
}

/// Refuse `country` where it could not join a federation in the game.
fn check_joiner(s: &Session, country: u32, members: &[u32]) -> Result<(), OpError> {
    let found = live(&s.doc, Table::Country, country)?.ok_or(OpError::UnknownCountry(country))?;
    if !makes_pacts(&found.node, found.src) {
        return Err(refused_of(&s.graph, "errors.op.cannot_join", country));
    }
    if some_id(&found.node, keys::FEDERATION, found.src).is_some() {
        return Err(refused_of(&s.graph, "errors.op.in_a_federation", country));
    }
    let relations: Vec<&Node> = (found.node.find(keys::RELATIONS_MANAGER, found.src))
        .map(|manager| manager.find_all(keys::RELATION, found.src).collect())
        .unwrap_or_default();
    for &member in members {
        let at_war = (relations.iter())
            .filter(|held| some_id(held, keys::COUNTRY, found.src) == Some(member))
            .any(|held| {
                // `hostile` alone stays once a war is over.
                let wars = held.find(keys::WARS, found.src);
                wars.is_some_and(|wars| !wars.children().is_empty())
            });
        if at_war {
            return Err(refused_pair(
                s,
                "errors.op.at_war_with_member",
                country,
                member,
            ));
        }
    }
    Ok(())
}

pub(crate) fn plan_add(
    plan: &mut Plan,
    s: &Session,
    federation: u32,
    country: u32,
) -> Result<Message, OpError> {
    let doc = &s.doc;
    let row = federation_row(doc, federation)?;
    let members = some_ids(&row.node, keys::MEMBERS, row.src);
    check_joiner(s, country, &members)?;
    for &member in &members {
        for (own, with) in [(country, member), (member, country)] {
            bind(plan, s, own, with, keys::ALLIANCE)?;
        }
    }
    let edit = plan.edit_record(doc, row.anchor)?;
    id_list::unlist(edit, &lists::other::ASSOCIATES, &[country])?;
    id_list::append(edit, &lists::other::MEMBERS, &[country])?;
    drop_key(plan, doc, country, keys::ASSOCIATED_FEDERATION)?;
    write_key(
        country_edit(plan, doc, country)?,
        &[],
        &FEDERATION,
        Some(&federation.to_string()),
    )?;
    Ok(Message::new("ops.joined_federation").arg("country", named_country(&s.graph, country)))
}

pub(crate) fn plan_president(
    plan: &mut Plan,
    s: &Session,
    federation: u32,
    country: u32,
) -> Result<Message, OpError> {
    let row = federation_row(&s.doc, federation)?;
    let members = check_member(s, &row, country)?;
    if some_id(&row.node, keys::LEADER, row.src) == Some(country) {
        return Err(refused_of(
            &s.graph,
            "errors.op.is_president_already",
            country,
        ));
    }
    (plan.edit_record(&s.doc, row.anchor)?).set_scalar(&[keys::LEADER], country.to_string())?;
    // Only the federation's row is written, and what each member's page says of it has changed.
    for member in members {
        plan.stale(Subject::Country(member));
    }
    Ok(Message::new("ops.set_president").arg("country", named_country(&s.graph, country)))
}
