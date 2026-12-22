//! `SetLeaderLevel`, `SetLeaderAge` and `RenameLeader`: the lines of one living leader.

use crate::date::{GameDate, YEAR_DAYS};
use crate::document::Document;
use crate::emit::quoted;
use crate::entity::facts::leader::{died, full_names, leader_name, years_aged};
use crate::format::save::check_version;
use crate::format::save::write::empire_name::literal_name;
use crate::format::save::write::flags::today;
use crate::format::save::write::restore::{exact_inverse, live};
use crate::format::save::write::set_date::is_never;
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

/// Plan the inverse from `undo`, which writes the old value as `same` would, and so checks it as
/// `same` would: a value this op refuses comes back through the whole leader.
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

/// Refuse `number`, named `what` in the error, when it is more than the 32 bits with a sign the
/// game reads it into.
fn check_fits(what: &'static str, number: i64) -> Result<(), OpError> {
    i32::try_from(number)
        .map(drop)
        .map_err(|_| OpError::InvalidText {
            what,
            text: number.to_string(),
        })
}

/// Write `level`, returning the old one. Experience counts within a level, and what counted
/// in a higher one may be more than a lower one holds.
fn write_level(edit: &mut Edit, leader: u32, level: u32) -> Result<u32, OpError> {
    if level == 0 {
        return Err(OpError::ZeroLeaderLevel);
    }
    check_fits("errors.what.leader_level", i64::from(level))?;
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
/// `age=0` on that `date`, as the game writes a leader it hired. The days it did not age stay,
/// and put the birthday as much further back.
fn write_age(edit: &mut Edit, leader: u32, today: GameDate, age: u32) -> Result<i64, OpError> {
    const WHAT: &str = "errors.what.leader_age";
    let stored: i64 = scalar(edit, keys::AGE)?;
    let since: GameDate = scalar(edit, keys::DATE)?;
    let frozen: i64 = match edit.entity()?.find(keys::DAYS_FROZEN, &edit.buf) {
        Some(_) => scalar(edit, keys::DAYS_FROZEN)?,
        None => 0,
    };
    let years = years_aged(today, since, frozen);
    let old = stored.saturating_add(years);
    let age = i64::from(age);
    check_fits(WHAT, age)?;
    if age == old {
        return Err(OpError::unchanged(
            Message::new("errors.unchanged.leader_age")
                .arg("leader", leader.to_string())
                .arg("age", age as f64),
        ));
    }
    if age >= years {
        let stored = age.saturating_sub(years);
        check_fits(WHAT, stored)?;
        edit.set_scalar(&[keys::AGE], stored.to_string())?;
        return Ok(old);
    }
    let back = frozen.saturating_add(age * YEAR_DAYS);
    let mut born = today.add_days(back.saturating_neg());
    // `SetDate` would leave a birthday on such a date where it is. A day older is the same age.
    if born.is_some_and(is_never) {
        born = born.and_then(|date| date.add_days(-1));
    }
    let born =
        born.ok_or_else(|| edit.parse_error(0, "a birthday out of the years a date holds"))?;
    edit.set_scalar(&[keys::AGE], "0")?;
    edit.set_scalar(&[keys::DATE], quoted(&born.to_string()))?;
    Ok(old)
}

/// Write `name` as the leader's name, and as the copy of it a leader made in the empire
/// creator has in its `design`.
fn write_name(edit: &mut Edit, doc: &Document, leader: u32, name: &str) -> Result<(), OpError> {
    check_name(name)?;
    let entity = edit.entity()?.clone();
    let names = match full_names(&entity, &edit.buf) {
        Ok(names) => names,
        Err(at) => {
            // A save before Stellaris 4.0 may write a `first_name` and a `second_name`.
            check_version(doc)?;
            return Err(edit.parse_error(at.span().start, "missing full_names"));
        }
    };
    let mut changed = false;
    for full in names {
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
