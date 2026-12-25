//! `AddParagon`: a named leader the game's scripts make once, with the species, the event target,
//! the flags, the variables and the deposits that go beside them.

use std::slice;

use crate::document::Document;
use crate::emit::leader::{ParagonLines, species_entry};
use crate::entity::facts::paragon::presence;
use crate::entity::facts::species::species_row;
use crate::format::save::alloc::SlotTable;
use crate::format::save::write::leader_roster::{Leader, check_new, write_new};
use crate::format::save::write::place;
use crate::format::save::write::restore::Saved;
use crate::format::save::write::shared::write_slot;
use crate::format::save::write::{deposits, event_target, flags, pending_event, variables};
use crate::message::Message;
use crate::ops::rules::{Form, check_text, named_country, named_leader};
use crate::ops::{Emitted, FlagHolder, OpError, Plan, Planned, SavedTable};
use crate::session::Session;
use crate::views::leader_roster::{
    NewLeader, NewParagon, ParagonHints, ParagonPresence, ParagonSpecies,
};
use crate::views::leaders::LeaderDesign;

/// A paragon, a named leader the game's scripts make once, last in an empire's `owned_leaders`. The
/// leader is written as `AddLeader` writes one, with the lines a paragon's entry has beside them,
/// and as a species of their own, a `species_db` row past the highest, or as the species of the
/// save `species` names. The global `saved_event_target` named `event_target` names them: the
/// save's one when it has it, as after they died, else a new one. Each of `global_flags` the save
/// lacks is set on its date, and so is each of `country_flags` the country lacks, in its `flags`.
/// Each of `variables` the country lacks goes in its place by name in the country's `variables`,
/// and one it has keeps its value. Each of `capital_deposits` the planet of the country's capital
/// has none of is added to it as `AddDeposit` adds one, and a country without such a planet gets
/// none. Each of `events` not waiting on the country already is left there as `AddGray` leaves one.
/// `last_created_species_ref` stays, as the game numbers its next species past the row.
pub(crate) fn plan_add(
    plan: &mut Plan,
    s: &Session,
    country: u32,
    paragon: &NewParagon,
) -> Result<Planned, OpError> {
    let doc = &s.doc;
    let mut species = SlotTable::species(doc)?;
    let slot = species.append();
    let own = match &paragon.species {
        ParagonSpecies::New(_) => slot.id(),
        &ParagonSpecies::Held { species } => species,
    };
    let leader = leader(paragon, own);
    check_new(&leader)?;
    check_rest(doc, paragon)?;
    check_absent(s, paragon)?;

    let id = write_new(plan, doc, country, &leader, Some(lines(paragon)))?;
    let mut saved = Saved::default();
    if let ParagonSpecies::New(new) = &paragon.species {
        saved.absent(SavedTable::Species, slot.id());
        let entry = |indent: &[u8]| species_entry(indent, slot.id(), new, &paragon.portrait);
        write_slot(plan, doc, slot, &mut species, Emitted::Record, entry)?;
    }
    saved.keep_held(doc, SavedTable::Country, country)?;
    saved.keep_held(doc, SavedTable::LastCreatedLeader, 0)?;
    saved.absent(SavedTable::Leader, id);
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
    if !paragon.country_flags.is_empty() {
        let today = flags::set_today(doc)?;
        let new = (paragon.country_flags.iter())
            .map(|flag| (flag.as_str(), today.clone()))
            .collect();
        let edit = plan.edit_country(doc, country)?;
        flags::add_missing(edit, new, &place::country::FLAGS)?;
    }
    let edit = plan.edit_country(doc, country)?;
    variables::add_missing(edit, &paragon.variables)?;
    pending_event::add(edit, country, &paragon.events)?;
    let deposits = deposits::add_to_capital(plan, doc, country, &paragon.capital_deposits)?;

    let description = Message::new("ops.added_paragon")
        .arg("leader", named_leader(&s.graph.names, &paragon.name, id))
        .arg("empire", named_country(&s.graph, country));
    let undone = Message::new("ops.undid").arg("edit", description.clone());
    Ok(Planned {
        inverse: deposits::with_removals(&deposits, vec![saved.undoing(&description)], undone),
        description,
    })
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

/// Refuse what of `paragon` a leader has no place for, when a save cannot hold it, and a species
/// the save does not hold.
fn check_rest(doc: &Document, paragon: &NewParagon) -> Result<(), OpError> {
    match &paragon.species {
        ParagonSpecies::New(species) => {
            check_text("errors.what.species_class", &species.class, Form::Bare)?;
            if let Some(list) = &species.name_list {
                check_text("errors.what.species_name_list", list, Form::Bare)?;
            }
            for key in &species.traits {
                check_text("errors.what.species_trait", key, Form::Bare)?;
            }
        }
        &ParagonSpecies::Held { species } => {
            species_row(doc, species).ok_or(OpError::UnknownSpecies(species))?;
        }
    }
    if let Some(name) = &paragon.event_target {
        check_text("errors.what.event_target_name", name, Form::Bare)?;
    }
    for flag in paragon.global_flags.iter().chain(&paragon.country_flags) {
        check_text("errors.what.flag", flag, Form::Bare)?;
    }
    variables::check(&paragon.variables)?;
    for kind in &paragon.capital_deposits {
        deposits::check_deposit_kind(kind)?;
    }
    paragon.events.iter().try_for_each(pending_event::check)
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
