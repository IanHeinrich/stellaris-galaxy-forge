//! `SetLeaderLevel`, `SetLeaderAge` and `RenameLeader`: the lines of one living leader.

use crate::date::GameDate;
use crate::document::Document;
use crate::emit::quoted;
use crate::entity::facts::leader::{died, leader_name};
use crate::format::save::check_version;
use crate::format::save::write::empire_name::literal_name;
use crate::format::save::write::flags::today;
use crate::format::save::write::restore::{exact_inverse, live};
use crate::format::save::write::teardown::some_id;
use crate::keys;
use crate::message::Message;
use crate::ops::rules::{check_name, named_leader};
use crate::ops::{Edit, Op, OpError, Plan, Planned, SavedTable, Subject};
use crate::session::Session;

pub(crate) fn plan_level(
    plan: &mut Plan,
    s: &Session,
    leader: u32,
    level: u32,
) -> Result<Planned, OpError> {
    if level == 0 {
        return Err(OpError::ZeroLeaderLevel);
    }
    let (edit, named) = open(plan, s, leader)?;
    let old = write_level(edit, leader, level)?;
    let key = match level > old {
        true => "ops.raised_leader",
        false => "ops.lowered_leader",
    };
    let description = Message::new(key)
        .arg("leader", named)
        .arg("old", old)
        .arg("new", level);
    let same = Op::SetLeaderLevel { leader, level: old };
    planned(&s.doc, edit, leader, description, same, |edit| {
        write_level(edit, leader, old).map(drop)
    })
}

pub(crate) fn plan_age(
    plan: &mut Plan,
    s: &Session,
    leader: u32,
    age: u32,
) -> Result<Planned, OpError> {
    let today = today(&s.doc)?;
    let (edit, named) = open(plan, s, leader)?;
    let old = write_age(edit, leader, today, age)?;
    let description = Message::new("ops.set_leader_age")
        .arg("leader", named)
        .arg("old", old as f64)
        .arg("new", age);
    // A leader dated after today may be younger than 0, which this op cannot write.
    let old = u32::try_from(old).unwrap_or_default();
    let same = Op::SetLeaderAge { leader, age: old };
    planned(&s.doc, edit, leader, description, same, |edit| {
        write_age(edit, leader, today, old).map(drop)
    })
}

pub(crate) fn plan_rename(
    plan: &mut Plan,
    s: &Session,
    leader: u32,
    name: &str,
) -> Result<Planned, OpError> {
    check_name(name)?;
    let (edit, named) = open(plan, s, leader)?;
    let old = leader_name(edit.entity()?, &edit.buf).key;
    write_name(edit, &s.doc, leader, name)?;
    let description = Message::new("ops.renamed")
        .arg("old", named)
        .arg("new", name);
    let same = Op::RenameLeader {
        leader,
        name: old.clone(),
    };
    planned(&s.doc, edit, leader, description, same, |edit| {
        write_name(edit, &s.doc, leader, &old)
    })
}

/// The edit for living leader `leader`, and what a description calls it. Its country is
/// stale with it, because the empire's page lists it.
fn open<'p>(
    plan: &'p mut Plan,
    s: &Session,
    leader: u32,
) -> Result<(&'p mut Edit, Message), OpError> {
    let found = live(&s.doc, SavedTable::Leader, leader)?
        .filter(|found| !died(&found.node, found.src))
        .ok_or(OpError::UnknownEntity {
            table: SavedTable::Leader,
            id: leader,
        })?;
    let name = leader_name(&found.node, found.src);
    let country = some_id(&found.node, keys::COUNTRY, found.src);
    if let Some(id) = country.filter(|id| s.graph.countries.iter().any(|c| c.id == *id)) {
        plan.stale(Subject::Country(id));
    }
    let edit = plan.edit_record(&s.doc, found.anchor)?;
    Ok((edit, named_leader(&s.graph.names, &name, leader)))
}

fn planned(
    doc: &Document,
    edit: &Edit,
    leader: u32,
    description: Message,
    same: Op,
    undo: impl FnOnce(&mut Edit) -> Result<(), OpError>,
) -> Result<Planned, OpError> {
    let inverse = exact_inverse(
        doc,
        edit,
        (SavedTable::Leader, leader),
        &description,
        same,
        undo,
    )?;
    Ok(Planned {
        description,
        inverse,
    })
}

/// Write `level`, returning the old one. Experience counts within a level, and what counted
/// in a higher one may be more than a lower one holds.
fn write_level(edit: &mut Edit, leader: u32, level: u32) -> Result<u32, OpError> {
    let old = scalar(edit, keys::LEVEL)?;
    if level == old {
        return Err(OpError::unchanged(
            Message::new("errors.unchanged.leader_level")
                .arg("leader", leader.to_string())
                .arg("level", level),
        ));
    }
    edit.set_scalar(&[keys::LEVEL], level.to_string())?;
    if level < old {
        let entity = edit.entity()?.clone();
        for line in entity.find_all(keys::EXPERIENCE, &edit.buf.clone()) {
            edit.bytes().remove_statement(line.span());
        }
    }
    Ok(old)
}

/// Make the leader `age` on the day `today`, returning the age it was. The save counts the
/// years from the leader's `date` on, so one younger than those is given a birthday instead,
/// `age=0` on that `date`, as the game writes a leader it hired.
fn write_age(edit: &mut Edit, leader: u32, today: GameDate, age: u32) -> Result<i64, OpError> {
    let stored: i64 = scalar(edit, keys::AGE)?;
    let since: GameDate = scalar(edit, keys::DATE)?;
    let years = today.years_since(since);
    let old = stored.saturating_add(years);
    let age = i64::from(age);
    if age == old {
        return Err(OpError::unchanged(
            Message::new("errors.unchanged.leader_age")
                .arg("leader", leader.to_string())
                .arg("age", age as f64),
        ));
    }
    if age >= years {
        edit.set_scalar(&[keys::AGE], (age - years).to_string())?;
        return Ok(old);
    }
    let born = today
        .add_years(-age)
        .ok_or_else(|| edit.parse_error(0, "a birthday out of the years a date holds"))?;
    edit.set_scalar(&[keys::AGE], "0")?;
    edit.set_scalar(&[keys::DATE], quoted(&born.to_string()))?;
    Ok(old)
}

/// Write `name` as the leader's name, and as the copy of it a leader made in the empire
/// creator has in its `design`.
fn write_name(edit: &mut Edit, doc: &Document, leader: u32, name: &str) -> Result<(), OpError> {
    let entity = edit.entity()?.clone();
    let design = entity.find(keys::DESIGN, &edit.buf);
    let mut changed = false;
    for holder in std::iter::once(&entity).chain(design) {
        let Some(names) = holder.find(keys::NAME, &edit.buf) else {
            continue;
        };
        let Some(full) = names.find(keys::FULL_NAMES, &edit.buf) else {
            // A save before Stellaris 4.0 may write a `first_name` and a `second_name`.
            check_version(doc)?;
            return Err(edit.parse_error(names.span().start, "missing full_names"));
        };
        if let Some((span, text)) = literal_name(edit, full, name) {
            edit.replace_span(span, text);
            changed = true;
        }
    }
    match changed {
        true => Ok(()),
        false => Err(OpError::unchanged(
            Message::new("errors.unchanged.leader_name").arg("leader", leader.to_string()),
        )),
    }
}

/// The value of the leader's `key` line.
fn scalar<T: std::str::FromStr>(edit: &Edit, key: &str) -> Result<T, OpError> {
    let span = edit.scalar(&[key])?;
    let text = edit.text(span);
    text.trim_matches('"')
        .parse()
        .map_err(|_| edit.parse_error(span.start, format!("{key} reads as {text}")))
}
