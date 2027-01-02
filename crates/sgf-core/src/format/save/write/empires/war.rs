//! `DeleteWar` and `RemoveFromWar`: a war ended for everyone in it, and one empire taken out of a
//! war that goes on, each as a white peace. Who owns or claims what is not written: the game gives
//! the occupied colonies back within days.

use crate::cst::Node;
use crate::document::Document;
use crate::emit::{Lines, quoted};
use crate::format::save::alloc::{TableEnd, next_id};
use crate::format::save::read::dates::today;
use crate::format::save::read::diplomacy::PRIMARY;
use crate::format::save::read::government::block;
use crate::format::save::read::table_rows::{Found, live, live_where, some_id};
use crate::format::save::write::empires::diplomacy::relation_with;
use crate::format::save::write::flags;
use crate::format::save::write::id_list::{held, items, unlist, unlist_in};
use crate::format::save::write::lists::country::{RELATION_WARS, WAR_ALLIES, WARS};
use crate::format::save::write::table_rows::{country_edit, tombstone_all};
use crate::keys;
use crate::message::Message;
use crate::ops::rules::named_country;
use crate::ops::{Emitted, FlagHolder, OpError, Plan, WarFlags};
use crate::projections::read;
use crate::session::Session;
use crate::validate::links::Table;

/// The countries of each side of a war, with whether each leads it.
type Sides = [Vec<(u32, bool)>; 2];

const SIDES: [&str; 2] = [keys::ATTACKERS, keys::DEFENDERS];

fn sides(row: &Node, src: &[u8]) -> Sides {
    SIDES.map(|side| {
        (block(row, side, src).map_or(&[][..], Node::children).iter())
            .filter_map(|member| {
                let leads = read::scalar(member, keys::CALL_TYPE, src) == Some(PRIMARY);
                Some((some_id(member, keys::COUNTRY, src)?, leads))
            })
            .collect()
    })
}

fn ids(side: &[(u32, bool)]) -> Vec<u32> {
    side.iter().map(|&(country, _)| country).collect()
}

fn war_row(doc: &Document, war: u32) -> Result<Found<'_>, OpError> {
    live(doc, Table::War, war)?.ok_or_else(|| {
        OpError::not_found(Message::new("errors.op.unknown_war").arg("war", war.to_string()))
    })
}

/// The sides of every war but `war`, whose allies stay allies.
fn other_sides(doc: &Document, war: u32) -> Result<Vec<Vec<u32>>, OpError> {
    let rows = live_where(doc, Table::War, |_| true, |_, _| true)?;
    Ok((rows.iter())
        .filter(|(id, _)| *id != war)
        .flat_map(|(_, row)| sides(&row.node, row.src))
        .map(|side| ids(&side))
        .collect())
}

/// Take `war` out of what `country` holds of each of `enemies`, which are hostile no more once no
/// other war is between them.
fn part(
    plan: &mut Plan,
    doc: &Document,
    war: u32,
    country: u32,
    enemies: &[u32],
) -> Result<(), OpError> {
    let edit = country_edit(plan, doc, country)?;
    for &enemy in enemies {
        let Some(relation) = relation_with(edit, enemy)?.cloned() else {
            continue;
        };
        let Some(wars) = relation.find(keys::WARS, &edit.buf).cloned() else {
            continue;
        };
        let last = items(edit, &wars).iter().all(|&(id, _)| id == war);
        unlist_in(edit, &wars, &RELATION_WARS, &[war]);
        let hostile = relation.find(keys::HOSTILE, &edit.buf).map(Node::span);
        if let Some(hostile) = hostile.filter(|_| last) {
            edit.bytes().remove_statement(hostile);
        }
    }
    Ok(())
}

/// Take out of the allies `country` has in its wars the one that is `gone`, or for `None` every one,
/// but those beside it in one of `others`. The game leaves empires in the list that are long gone.
fn leave_allies(
    plan: &mut Plan,
    doc: &Document,
    country: u32,
    gone: Option<u32>,
    others: &[Vec<u32>],
) -> Result<(), OpError> {
    let still =
        |ally: &u32| (others.iter()).any(|side| side.contains(&country) && side.contains(ally));
    let edit = country_edit(plan, doc, country)?;
    let mut allies = held(edit, &WAR_ALLIES)?;
    allies.retain(|ally| gone.is_none_or(|gone| gone == *ally) && !still(ally));
    unlist(edit, &WAR_ALLIES, &allies)?;
    Ok(())
}

/// A truce from today between each of `countries` and each of `enemies`, in a row of its own as the
/// game writes most, in place of any the two have.
fn add_truces(
    plan: &mut Plan,
    doc: &Document,
    countries: &[u32],
    enemies: &[u32],
) -> Result<(), OpError> {
    let date = quoted(&today(doc)?.to_string());
    let mut next = next_id(doc, Table::Truce)?;
    let mut end = TableEnd::of(doc, Table::Truce)?;
    for &country in countries {
        for &enemy in enemies {
            let mut w = Lines::new(end.indent());
            w.open(0, &next.to_string());
            w.open(1, keys::NAME);
            w.pair(2, keys::KEY, &quoted(""));
            w.close(1);
            w.date(1, keys::START_DATE, &date);
            w.pair(1, keys::TRUCE_TYPE, "war");
            w.close(0);
            plan.emit(Emitted::Record, end.at(), end.shape(w.into_bytes()));
            hold_truce(plan, doc, country, enemy, next)?;
            hold_truce(plan, doc, enemy, country, next)?;
            next += 1;
        }
    }
    Ok(())
}

fn hold_truce(
    plan: &mut Plan,
    doc: &Document,
    country: u32,
    other: u32,
    truce: u32,
) -> Result<(), OpError> {
    let edit = country_edit(plan, doc, country)?;
    let Some(relation) = relation_with(edit, other)?.cloned() else {
        return Ok(());
    };
    let held = (relation.find(keys::TRUCE, &edit.buf)).and_then(Node::scalar_span);
    match (
        held,
        relation.find(keys::COUNTRY, &edit.buf).map(Node::span),
    ) {
        (Some(held), _) => edit.replace_span(held, truce.to_string()),
        (None, Some(after)) => {
            let line = format!("{}={truce}", keys::TRUCE);
            edit.bytes().insert_after(after.end, &line);
        }
        (None, None) => {}
    }
    Ok(())
}

fn change_flags(plan: &mut Plan, s: &Session, change: &WarFlags) -> Result<(), OpError> {
    let on = |name: &String| (s.graph.global_flags.iter()).any(|held| held.name == *name);
    let mut cleared = change.cleared.iter().filter(|name| on(name)).peekable();
    if cleared.peek().is_none() {
        return Ok(());
    }
    for name in cleared {
        flags::plan_remove(plan, s, FlagHolder::Galaxy, name)?;
    }
    for name in change.set.iter().filter(|name| !on(name)) {
        flags::plan_add(plan, s, FlagHolder::Galaxy, name)?;
    }
    Ok(())
}

/// The war as its sides' leaders name it.
fn named(s: &Session, sides: &Sides, message: Message) -> Message {
    let leader = |side: &[(u32, bool)]| {
        (side.iter().find(|&&(_, leads)| leads))
            .or(side.first())
            .map(|&(country, _)| named_country(&s.graph, country))
    };
    let [attacker, defender] = [leader(&sides[0]), leader(&sides[1])];
    match (attacker, defender) {
        (Some(attacker), Some(defender)) => {
            message.arg("attacker", attacker).arg("defender", defender)
        }
        _ => message.arg("attacker", "?").arg("defender", "?"),
    }
}

pub(crate) fn plan_delete(
    plan: &mut Plan,
    s: &Session,
    war: u32,
    truce: bool,
    flags: &WarFlags,
) -> Result<Message, OpError> {
    let doc = &s.doc;
    let row = war_row(doc, war)?;
    let sides = sides(&row.node, row.src);
    let others = other_sides(doc, war)?;
    let [attackers, defenders] = [ids(&sides[0]), ids(&sides[1])];
    for (side, enemies) in [(&attackers, &defenders), (&defenders, &attackers)] {
        for &country in side {
            part(plan, doc, war, country, enemies)?;
            unlist(country_edit(plan, doc, country)?, &WARS, &[war])?;
            leave_allies(plan, doc, country, None, &others)?;
        }
    }
    tombstone_all(plan, doc, &[(Table::War, war, row.anchor)])?;
    if truce {
        add_truces(plan, doc, &attackers, &defenders)?;
    }
    change_flags(plan, s, flags)?;
    let message = Message::new(match truce {
        true => "ops.ended_war_with_truce",
        false => "ops.ended_war",
    });
    Ok(named(s, &sides, message))
}

pub(crate) fn plan_remove_from(
    plan: &mut Plan,
    s: &Session,
    war: u32,
    country: u32,
    truce: bool,
) -> Result<Message, OpError> {
    let doc = &s.doc;
    let row = war_row(doc, war)?;
    let sides = sides(&row.node, row.src);
    let found = (sides.iter().enumerate()).find_map(|(at, side)| {
        let &(_, leads) = side.iter().find(|&&(member, _)| member == country)?;
        Some((at, leads))
    });
    let refused = |key| {
        let message = Message::new(key).arg("country", named_country(&s.graph, country));
        Err(OpError::refused(named(s, &sides, message)))
    };
    let at = match found {
        None => return refused("errors.op.not_in_war"),
        Some((_, true)) => return refused("errors.op.leads_war"),
        Some((at, false)) => at,
    };
    let others = other_sides(doc, war)?;
    let side = ids(&sides[at]);
    let enemies = ids(&sides[1 - at]);
    part(plan, doc, war, country, &enemies)?;
    for &enemy in &enemies {
        part(plan, doc, war, enemy, &[country])?;
    }
    unlist(country_edit(plan, doc, country)?, &WARS, &[war])?;
    leave_allies(plan, doc, country, None, &others)?;
    for &ally in side.iter().filter(|&&ally| ally != country) {
        leave_allies(plan, doc, ally, Some(country), &others)?;
    }
    let leader = (sides[at].iter().find(|&&(_, leads)| leads)).map(|&(leader, _)| leader);
    let edit = plan.edit_record(doc, row.anchor)?;
    let members = (edit.entity()?.find(SIDES[at], &edit.buf)).map(|side| side.children().to_vec());
    for member in members.into_iter().flatten() {
        if some_id(&member, keys::COUNTRY, &edit.buf) == Some(country) {
            edit.bytes().remove_statement(member.span());
        } else if some_id(&member, keys::CALLER, &edit.buf) == Some(country) {
            // Those it called in itself stay, as if the leader had.
            let caller = (member.find(keys::CALLER, &edit.buf)).and_then(Node::scalar_span);
            if let (Some(caller), Some(leader)) = (caller, leader) {
                edit.replace_span(caller, leader.to_string());
            }
        }
    }
    if truce {
        add_truces(plan, doc, &[country], &enemies)?;
    }
    let message = Message::new(match truce {
        true => "ops.left_war_with_truce",
        false => "ops.left_war",
    });
    Ok(named(
        s,
        &sides,
        message.arg("country", named_country(&s.graph, country)),
    ))
}
