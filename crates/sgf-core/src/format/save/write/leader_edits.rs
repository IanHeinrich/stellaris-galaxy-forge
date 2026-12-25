//! `SetLeaderLevel`, `SetLeaderAge`, `RenameLeader`, `AddLeaderTrait` and `RemoveLeaderTrait`:
//! the lines of one living leader.

use crate::cst::Node;
use crate::date::{GameDate, YEAR_DAYS};
use crate::document::Document;
use crate::emit::quoted;
use crate::entity::facts::leader::{ENVOY, died, full_names, leader_name, years_aged};
use crate::format::save::check_version;
use crate::format::save::write::empire_name::literal_name;
use crate::format::save::write::flags::today;
use crate::format::save::write::place::{self, insert_key};
use crate::format::save::write::restore::{exact_inverse, live};
use crate::format::save::write::set_date::is_never;
use crate::format::save::write::teardown::some_id;
use crate::format::save::write::traits::{self, TraitLine, trait_lines};
use crate::keys;
use crate::message::Message;
use crate::ops::rules::{
    Form, TOP_LEADER_LEVEL, check_name, check_text, listed, named_leader, named_trait,
};
use crate::ops::{Edit, Op, OpError, Plan, Planned, SavedTable, Subject};
use crate::projections::read;
use crate::session::Session;

/// A living leader's `level`. Lowering it takes out the leader's `experience`, which counts within
/// a level; raising it keeps that. In a Stellaris 4.x save, and but for an envoy, each level up to
/// `crate::ops::rules::TOP_LEADER_LEVEL` is a trait pick. A raise adds them to the ones waiting: an
/// offer is on the table as `available_trait` lines, and `available_trait_selections` counts the
/// picks after it. With no offer there it writes `offer` as the first of the picks, and none of
/// them when `offer` is empty. Lowering takes as many of the waiting picks back, the offer last.
pub(crate) fn plan_level(
    plan: &mut Plan,
    s: &Session,
    leader: u32,
    level: u32,
    offer: &[String],
) -> Result<Planned, OpError> {
    let (edit, named) = open(plan, s, leader)?;
    // Before Stellaris 4.0 the levels bring other picks, and an envoy has no traits.
    let picks = check_version(&s.doc).is_ok()
        && read::text(edit.entity()?, keys::CLASS, &edit.buf) != ENVOY;
    let write = |edit: &mut Edit, level, offer: &[String]| {
        offer.iter().try_for_each(|key| check_trait(key))?;
        let old = write_level(edit, leader, level)?;
        let taken = match picks {
            true => write_picks(edit, old, level, offer)?,
            false => Vec::new(),
        };
        Ok::<_, OpError>((old, taken))
    };
    let (old, taken) = write(edit, level, offer)?;
    let key = match level > old {
        true => "ops.raised_leader",
        false => "ops.lowered_leader",
    };
    let description = Message::new(key)
        .arg("leader", named)
        .arg("old", old)
        .arg("new", level);
    let same = Op::SetLeaderLevel {
        leader,
        level: old,
        offer: taken.clone(),
    };
    planned(&s.doc, edit, leader, description, same, |edit| {
        write(edit, old, &taken).map(drop)
    })
}

/// The save stores the age on the leader's own `date`, so this writes `age` less the whole years
/// since then, its `days_frozen` not counted. For a leader younger than those years it writes
/// `age=0` and moves `date` to the birthday, the save's day and month `age` years back and those
/// days further, as the game dates a leader it hired; or to the day before one that `SetDate` reads
/// as "never".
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

/// A trait a living leader gains, as a `traits="…"` line. It takes the place of the first of
/// `replaces` the leader has, the others it has going with that one. With none of them it goes
/// after the leader's last trait, or before its `level` where the game writes the first.
pub(crate) fn plan_add_trait(
    plan: &mut Plan,
    s: &Session,
    leader: u32,
    added: &str,
    replaces: &[String],
) -> Result<Planned, OpError> {
    check_trait(added)?;
    for lower in replaces {
        check_trait(lower)?;
    }
    let (edit, named) = open(plan, s, leader)?;
    let taken = write_trait(edit, leader, added, replaces)?;
    let names = &s.graph.names;
    let replaced = listed(taken.iter().map(|key| named_trait(names, key)).collect());
    let description = match replaced {
        Some(replaced) => Message::new("ops.gave_leader_trait_replacing").arg("replaced", replaced),
        None => Message::new("ops.gave_leader_trait"),
    }
    .arg("leader", named)
    .arg("trait", named_trait(names, added));
    let Some(lower) = taken.first() else {
        let same = Op::RemoveLeaderTrait {
            leader,
            r#trait: added.to_owned(),
        };
        return planned(&s.doc, edit, leader, description, same, |edit| {
            drop_trait(edit, leader, added)
        });
    };
    let higher = [added.to_owned()];
    let same = Op::AddLeaderTrait {
        leader,
        r#trait: lower.clone(),
        replaces: higher.to_vec(),
    };
    planned(&s.doc, edit, leader, description, same, |edit| {
        write_trait(edit, leader, lower, &higher).map(drop)
    })
}

pub(crate) fn plan_remove_trait(
    plan: &mut Plan,
    s: &Session,
    leader: u32,
    removed: &str,
) -> Result<Planned, OpError> {
    check_trait(removed)?;
    let (edit, named) = open(plan, s, leader)?;
    drop_trait(edit, leader, removed)?;
    let description = Message::new("ops.removed_leader_trait")
        .arg("leader", named)
        .arg("trait", named_trait(&s.graph.names, removed));
    let same = Op::AddLeaderTrait {
        leader,
        r#trait: removed.to_owned(),
        replaces: Vec::new(),
    };
    planned(&s.doc, edit, leader, description, same, |edit| {
        write_trait(edit, leader, removed, &[]).map(drop)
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
pub(crate) fn check_fits(what: &'static str, number: i64) -> Result<(), OpError> {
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

/// Give the leader the trait picks that going from level `old` to `level` brings, or take them
/// back, as [`Op::SetLeaderLevel`] says. Returns the traits of an offer it took back.
fn write_picks(
    edit: &mut Edit,
    old: u32,
    level: u32,
    offer: &[String],
) -> Result<Vec<String>, OpError> {
    let (old, level) = (old.min(TOP_LEADER_LEVEL), level.min(TOP_LEADER_LEVEL));
    let offered = trait_lines(edit, &[], keys::AVAILABLE_TRAIT)?;
    let queued = match edit
        .entity()?
        .find(keys::AVAILABLE_TRAIT_SELECTIONS, &edit.buf)
    {
        Some(_) => scalar(edit, keys::AVAILABLE_TRAIT_SELECTIONS)?,
        None => 0,
    };
    let gained = level.saturating_sub(old);
    if gained > 0 && offered.is_empty() && !offer.is_empty() {
        write_queue(edit, queued, queued.saturating_add(gained - 1))?;
        for key in offer {
            let line = format!("{}={}", keys::AVAILABLE_TRAIT, quoted(key));
            insert_key(edit, &[], &place::leader::AVAILABLE_TRAIT, |_| line)?;
        }
    } else if gained > 0 && !offered.is_empty() {
        write_queue(edit, queued, queued.saturating_add(gained))?;
    }
    let lost = old.saturating_sub(level);
    if lost == 0 {
        return Ok(Vec::new());
    }
    write_queue(edit, queued, queued.saturating_sub(lost))?;
    if lost <= queued {
        return Ok(Vec::new());
    }
    for each in &offered {
        edit.bytes().remove_statement(each.line);
    }
    Ok(offered.into_iter().map(|each| each.key).collect())
}

/// Make the picks waiting behind the leader's offer `count` where they are `queued`. The game
/// writes no line for none.
fn write_queue(edit: &mut Edit, queued: u32, count: u32) -> Result<(), OpError> {
    const KEY: &str = keys::AVAILABLE_TRAIT_SELECTIONS;
    if count == queued {
        return Ok(());
    }
    let Some(span) = edit.entity()?.find(KEY, &edit.buf).map(Node::span) else {
        let line = format!("{KEY}={count}");
        return insert_key(
            edit,
            &[],
            &place::leader::AVAILABLE_TRAIT_SELECTIONS,
            |_| line,
        );
    };
    match count {
        0 => edit.bytes().remove_statement(span),
        _ => edit.set_scalar(&[KEY], count.to_string())?,
    }
    Ok(())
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

pub(crate) fn check_trait(key: &str) -> Result<(), OpError> {
    check_text("errors.what.leader_trait", key, Form::Bare)
}

/// Write trait `added` in the place of the first of `replaces` the leader has, taking the others
/// out, else after its last trait. Returns the traits it took out, in file order.
fn write_trait(
    edit: &mut Edit,
    leader: u32,
    added: &str,
    replaces: &[String],
) -> Result<Vec<String>, OpError> {
    let held = trait_lines(edit, &[], keys::TRAITS)?;
    if held.iter().any(|each| each.key == added) {
        return Err(unchanged_trait(
            "errors.unchanged.leader_trait_present",
            leader,
            added,
        ));
    }
    let value = quoted(added);
    let line = format!("{}={value}", keys::TRAITS);
    let taken: Vec<&TraitLine> = held
        .iter()
        .filter(|each| replaces.contains(&each.key))
        .collect();
    match (taken.split_first(), held.last()) {
        (Some((first, rest)), _) => {
            edit.replace_span(first.value, value);
            for lower in rest {
                edit.bytes().remove_statement(lower.line);
            }
        }
        (None, Some(last)) => edit.bytes().insert_after(last.line.end, &line),
        (None, None) => insert_key(edit, &[], &place::leader::TRAITS, |_| line)?,
    }
    Ok(taken.into_iter().map(|each| each.key.clone()).collect())
}

/// Take every line naming trait `removed` out of the leader.
fn drop_trait(edit: &mut Edit, leader: u32, removed: &str) -> Result<(), OpError> {
    match traits::drop_trait(edit, &[], keys::TRAITS, removed)? {
        true => Ok(()),
        false => Err(unchanged_trait(
            "errors.unchanged.leader_trait_absent",
            leader,
            removed,
        )),
    }
}

fn unchanged_trait(how: &'static str, leader: u32, key: &str) -> OpError {
    OpError::unchanged(
        Message::new(how)
            .arg("leader", leader.to_string())
            .arg("trait", key),
    )
}

/// The value of the leader's `key` line.
fn scalar<T: std::str::FromStr>(edit: &Edit, key: &str) -> Result<T, OpError> {
    let span = edit.scalar(&[key])?;
    let text = edit.text(span);
    text.trim_matches('"')
        .parse()
        .map_err(|_| edit.parse_error(span.start, format!("{key} reads as {text}")))
}
