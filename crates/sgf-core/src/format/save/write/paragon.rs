//! `AddParagon`: a named leader the game's scripts make once, with the species, the event target
//! and the flags that go beside them.

use std::slice;

use crate::emit::leader::{ParagonLines, species_entry};
use crate::entity::facts::paragon::presence;
use crate::format::save::alloc::SlotTable;
use crate::format::save::write::leader_roster::{Leader, check_new, write_new};
use crate::format::save::write::place;
use crate::format::save::write::restore::Saved;
use crate::format::save::write::shared::write_slot;
use crate::format::save::write::{event_target, flags};
use crate::keys;
use crate::message::Message;
use crate::ops::rules::{Form, check_text, named_country, named_leader};
use crate::ops::{Emitted, FlagHolder, OpError, Plan, Planned, SavedTable};
use crate::session::Session;
use crate::views::leader_roster::{NewLeader, NewParagon, ParagonHints, ParagonPresence};
use crate::views::leaders::LeaderDesign;

pub(crate) fn plan_add(
    plan: &mut Plan,
    s: &Session,
    country: u32,
    paragon: &NewParagon,
) -> Result<Planned, OpError> {
    let doc = &s.doc;
    let mut species = SlotTable::species(doc)?;
    let slot = species.append();
    let leader = leader(paragon, slot.id());
    check_new(&leader)?;
    check_rest(paragon)?;
    check_absent(s, paragon)?;

    let id = write_new(plan, doc, country, &leader, Some(lines(paragon)))?;
    let entry =
        |indent: &[u8]| species_entry(indent, slot.id(), &paragon.species, &paragon.portrait);
    write_slot(plan, doc, slot, &mut species, Emitted::Record, entry)?;

    let mut saved = Saved::default();
    saved.keep_held(doc, SavedTable::Country, country)?;
    saved.keep_held(doc, SavedTable::LastCreatedLeader, 0)?;
    saved.absent(SavedTable::Leader, id);
    saved.absent(SavedTable::Species, slot.id());
    if let Some(name) = &paragon.event_target {
        event_target::name_leader(plan, s, &mut saved, name, id)?;
    }
    let mut held: Vec<&str> = s.graph.global_flags.iter().map(|f| &*f.name).collect();
    for flag in &paragon.global_flags {
        if !held.contains(&flag.as_str()) {
            saved.keep_held(doc, SavedTable::GlobalFlags, 0)?;
            flags::plan_add(plan, s, FlagHolder::Galaxy, flag, None)?;
            held.push(flag);
        }
    }
    set_on_country(plan, s, country, &paragon.country_flags)?;

    let description = Message::new("ops.added_paragon")
        .arg("leader", named_leader(&s.graph.names, &paragon.name, id))
        .arg("empire", named_country(&s.graph, country));
    Ok(Planned {
        inverse: saved.undoing(&description),
        description,
    })
}

/// Set each of `flags` country `country` lacks, on the save's date.
fn set_on_country(
    plan: &mut Plan,
    s: &Session,
    country: u32,
    flags: &[String],
) -> Result<(), OpError> {
    if flags.is_empty() {
        return Ok(());
    }
    let date = flags::today(&s.doc)?.hours().to_string();
    let edit = plan.edit_country(&s.doc, country)?;
    let block = edit.entity()?.find(keys::FLAGS, &edit.buf);
    let mut new: Vec<(&str, String)> = Vec::new();
    for flag in flags {
        let held = block.is_some_and(|block| block.find(flag, &edit.buf).is_some());
        if !held && !new.iter().any(|(set, _)| set == flag) {
            new.push((flag, date.clone()));
        }
    }
    flags::add_flags(edit, &new, &place::country::FLAGS)
}

/// `paragon` as a leader of species `species`, whose look the game writes with the first of
/// each choice its portrait has.
fn leader(paragon: &NewParagon, species: u32) -> NewLeader {
    let p = paragon.clone();
    NewLeader {
        design: Some(LeaderDesign {
            portrait: p.portrait.clone(),
            texture: Some(0),
            attachment: Some(0),
            clothes: Some(0),
        }),
        class: p.class,
        species,
        portrait: p.portrait,
        name: p.name,
        age: p.age,
        level: p.level,
        gender: p.gender,
        tier: Some(p.tier),
        traits: p.traits,
        ethic: p.ethic,
        flags: p.flags,
        custom_description: p.custom_description,
        custom_catch_phrase: p.custom_catch_phrase,
        job: None,
        background_stratum: None,
        background: None,
    }
}

fn lines(paragon: &NewParagon) -> ParagonLines {
    ParagonLines {
        immortal: paragon.immortal,
        event_leader: paragon.event_leader,
        hide_age: paragon.hide_age,
    }
}

/// Refuse the words of `paragon` a leader has no place for, when a save cannot hold them.
fn check_rest(paragon: &NewParagon) -> Result<(), OpError> {
    let species = &paragon.species;
    check_text("errors.what.species_class", &species.class, Form::Bare)?;
    if let Some(list) = &species.name_list {
        check_text("errors.what.species_name_list", list, Form::Bare)?;
    }
    for key in &species.traits {
        check_text("errors.what.species_trait", key, Form::Bare)?;
    }
    if let Some(name) = &paragon.event_target {
        check_text("errors.what.event_target_name", name, Form::Bare)?;
    }
    for flag in paragon.global_flags.iter().chain(&paragon.country_flags) {
        check_text("errors.what.flag", flag, Form::Bare)?;
    }
    Ok(())
}

/// Refuse a paragon some empire has, as one event target cannot name them both.
fn check_absent(s: &Session, paragon: &NewParagon) -> Result<(), OpError> {
    let hints = ParagonHints::from(paragon);
    let found = presence(&s.doc, slice::from_ref(&hints))?;
    let Some(&ParagonPresence::Alive { country, leader }) = found.first() else {
        return Ok(());
    };
    Err(OpError::unchanged(
        Message::new("errors.unchanged.paragon_alive")
            .arg("leader", Leader::living(s, leader)?.named)
            .arg("empire", named_country(&s.graph, country)),
    ))
}
