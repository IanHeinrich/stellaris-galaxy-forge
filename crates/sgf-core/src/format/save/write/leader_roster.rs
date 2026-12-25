//! `RecruitLeader`, `AddLeader`, `RemoveLeader` and `SetLeaderEmpire`: which leaders an empire
//! has. Its `owned_leaders` lists them, and its `standard_leader_module` those it may hire; both
//! are ids of the top-level `leaders`.

use crate::cst::Node;
use crate::document::Document;
use crate::emit::leader::{ParagonLines, leader_entry};
use crate::emit::quoted;
use crate::entity::facts::leader::{died, leader_name};
use crate::entity::facts::leader_roster::pool;
use crate::entity::facts::paragon::{
    event_story, stories_leaving, story_can_start, trait_progress, trait_story,
};
use crate::entity::facts::species::species_row;
use crate::entity::views::EntityKind;
use crate::format::save::alloc::{self, Counter, SLOT_MASK, SlotTable};
use crate::format::save::write::deposits;
use crate::format::save::write::flags::{self, today};
use crate::format::save::write::id_list::{Emptied, append_in, items, own_id, unlist_in};
use crate::format::save::write::leader_edits::{check_fits, check_trait};
use crate::format::save::write::leader_release::{Going, forget_saved, release};
use crate::format::save::write::leaders::is_post;
use crate::format::save::write::pending_event;
use crate::format::save::write::place;
use crate::format::save::write::restore::{
    Found, Saved, country_edit, live, take_out, tombstone_all,
};
use crate::format::save::write::shared::write_slot;
use crate::format::save::write::teardown::{some_id, some_ids};
use crate::format::save::write::variables;
use crate::format::save::{event_targets, pending_events};
use crate::keys;
use crate::message::Message;
use crate::ops::rules::{Form, check_text, named_country, named_leader};
use crate::ops::{Edit, Emitted, Op, OpError, Plan, Planned, SavedTable, ScriptVariable};
use crate::overlay::Anchor;
use crate::projections::name::NameTemplate;
use crate::projections::read::{self, flag_value};
use crate::session::Session;
use crate::views::leader_roster::{LeaderBackground, NewLeader, PendingEvent};

pub(crate) fn plan_recruit(plan: &mut Plan, s: &Session, leader: u32) -> Result<Planned, OpError> {
    let doc = &s.doc;
    let candidate = Leader::living(s, leader)?;
    let mut saved = Saved::default();
    let country = candidate
        .of_country(doc, |node, src| {
            let listed = pool(node, src).map(Node::children).unwrap_or_default();
            listed.iter().any(|item| own_id(item, src) == Some(leader))
        })?
        .ok_or_else(|| kept(leader, "errors.reason.no_candidate"))?;
    let today = quoted(&today(doc)?.to_string());

    let edit = country_edit(plan, doc, &mut saved, country)?;
    leave_pool(edit, leader)?;
    join(edit, country, leader)?;
    saved.keep(doc, SavedTable::Leader, leader, candidate.found.anchor)?;
    plan.edit_record(doc, candidate.found.anchor)?
        .set_scalar(&[keys::RECRUITMENT_DATE], today)?;

    let description = Message::new("ops.recruited_leader")
        .arg("leader", candidate.named)
        .arg("empire", named_country(&s.graph, country));
    Ok(Planned {
        inverse: saved.undoing(&description),
        description,
    })
}

/// A new leader last in an empire's `owned_leaders`, hired on the save's date and posted nowhere,
/// written as the game writes one it makes. They take the lowest dead slot of the `leaders` table
/// one generation on, or past the highest, and `last_created_leader` takes their id.
pub(crate) fn plan_add(
    plan: &mut Plan,
    s: &Session,
    country: u32,
    leader: &NewLeader,
) -> Result<Planned, OpError> {
    check_new(leader)?;
    check_origin(&s.doc, leader)?;
    let id = write_new(plan, &s.doc, country, leader, None)?;
    let description = Message::new("ops.added_leader")
        .arg("leader", named_leader(&s.graph.names, &leader.name, id))
        .arg("empire", named_country(&s.graph, country));
    // Dismissing them could take a story with it that was there before them.
    let inverse = if event_story(&leader.flags).is_some() {
        let mut saved = Saved::default();
        saved.keep_held(&s.doc, SavedTable::Country, country)?;
        saved.keep_held(&s.doc, SavedTable::LastCreatedLeader, 0)?;
        saved.absent(SavedTable::Leader, id);
        saved.undoing(&description)
    } else {
        Op::RemoveLeader { leader: id }
    };
    Ok(Planned {
        description,
        inverse,
    })
}

/// Write `leader` as the last of country `country`, with the lines of a paragon where `paragon`
/// gives them. Returns their id.
pub(crate) fn write_new(
    plan: &mut Plan,
    doc: &Document,
    country: u32,
    leader: &NewLeader,
    paragon: Option<ParagonLines>,
) -> Result<u32, OpError> {
    if live(doc, SavedTable::Country, country)?.is_none() {
        return Err(OpError::UnknownCountry(country));
    }
    let today = today(doc)?;
    let mut table = SlotTable::leaders(doc)?;
    let slot = table.take();
    let id = slot.id();
    let entry = |indent: &[u8]| leader_entry(indent, id, country, today, leader, paragon);
    write_slot(plan, doc, slot, &mut table, Emitted::Record, entry)?;
    join(plan.edit_country(doc, country)?, country, id)?;
    alloc::counter(doc, keys::LAST_CREATED_LEADER)?.set(plan, doc, id)?;
    Ok(id)
}

/// A leader an empire owns dismissed. Their entry becomes a tombstone, and they leave
/// `owned_leaders`, their council seat, and the ship, army or colony they lead; an empire losing
/// its `ruler` or `heir` loses that line, and the heir takes over on the first day, or the game
/// makes a new ruler. An envoy leaves the relations, spy network, federation, galactic community
/// and shroud patron they are at, an advocate their ideology, and a first contact under way waits
/// for another. An astral rift the leader is exploring keeps its progress and waits for another
/// explorer. Its fleet, which the game would keep missing in action until 9999, comes back idle to
/// the point it went missing from, to its owner's capital, a planet or an arkship, when that names
/// no system the save holds, and with neither to the centre of the system nearest to where it is
/// missing. The top-level `saved_leaders` get the null id for them. What else names them is left,
/// as the game leaves it for a leader who dies: saved event targets, the scopes of events under
/// way, finished rifts, dig sites and first contacts, and a country's own `saved_leaders`. An event
/// still waiting on the empire to start their story goes, for the paragons whose story
/// `event_story` knows, and so does the flag the hire set beside it. That flag goes from a story
/// under way too when the game takes it off for a leader who dies. Both stay while another of the
/// empire's leaders has the leader flag the story goes by.
///
/// A leader `AddLeader` added since the file was opened gives their slot back: a dead one they took
/// gets its tombstone back, and one past the end of the table goes with them when no other follows
/// it. One a saved event target names, as it does a paragon, leaves a tombstone of their own
/// instead, so that no later leader takes the id. `last_created_leader` goes back to the leader
/// added in the highest slot, which after a dismissal may not be the last one added.
pub(crate) fn plan_remove(plan: &mut Plan, s: &Session, leader: u32) -> Result<Planned, OpError> {
    let doc = &s.doc;
    let gone = Leader::living(s, leader)?;
    let country = gone.owner(doc)?;
    let mut saved = Saved::default();
    release(
        plan,
        s,
        &mut saved,
        &[(leader, Some(country))],
        Going::Alone,
    )?;
    forget_saved(plan, doc, &mut saved, &[leader])?;
    let anchor = gone.found.anchor;
    let description = Message::new("ops.dismissed_leader")
        .arg("leader", &gone.named)
        .arg("empire", named_country(&s.graph, country));
    if doc.added().get(EntityKind::Leader, leader).is_some() {
        give_back(plan, doc, &mut saved, leader, anchor)?;
    } else {
        let dead = (SavedTable::Leader, leader, anchor);
        tombstone_all(plan, doc, &mut saved, &[dead])?;
    }
    Ok(Planned {
        inverse: saved.undoing(&description),
        description,
    })
}

/// A leader an empire owns moved to `country`, ruler and heir included: they leave what
/// `RemoveLeader` takes a leader from, but `saved_leaders`, and go last in the new empire's
/// `owned_leaders`, posted nowhere, with its id as their `country`. Their `creator`, species,
/// traits and flags stay. When the game starts a story from one of their traits, as it does from
/// Keides', the new empire also gets each flag that stops it which the old one holds, with its
/// value, and the old one keeps them. When the old empire counts how far a leader with one of their
/// traits has come, as it does for Orun Veyth, the new one gets the count, or keeps its own when
/// that is as high or higher, and the flag beside it in the same way. The deposit that count works
/// through, as Th'aal Hask'Guron's does, is added to the new empire's capital as `AddParagon` adds
/// one, and the old capital keeps its own. An event `RemoveLeader` would take goes over with the
/// days it has left, and its flag with it, where `story_can_start`.
pub(crate) fn plan_set_empire(
    plan: &mut Plan,
    s: &Session,
    leader: u32,
    country: u32,
) -> Result<Planned, OpError> {
    let doc = &s.doc;
    let moved = Leader::living(s, leader)?;
    let from = moved.owner(doc)?;
    if live(doc, SavedTable::Country, country)?.is_none() {
        return Err(OpError::UnknownCountry(country));
    }
    if from == country {
        return Err(OpError::unchanged(
            Message::new("errors.unchanged.leader_empire")
                .arg("leader", moved.named)
                .arg("empire", named_country(&s.graph, country)),
        ));
    }
    let mut saved = Saved::default();
    release(plan, s, &mut saved, &[(leader, Some(from))], Going::Alone)?;
    let Found { anchor, node, src } = &moved.found;
    let edit = country_edit(plan, doc, &mut saved, country)?;
    join(edit, country, leader)?;
    let held: Vec<&str> = (node.find_all(keys::TRAITS, src))
        .filter_map(|line| line.scalar_str(src))
        .collect();
    let mut carried: Vec<&str> = Vec::new();
    carried.extend(trait_story(&held).iter().flat_map(|s| s.country_flags));
    let progress = trait_progress(&held);
    carried.extend(progress.map(|progress| progress.country_flag));
    let waits = (stories_leaving(doc, from, &[leader]).into_iter())
        .find(|story| story_can_start(doc, country, story));
    if let Some(old) = live(doc, SavedTable::Country, from)? {
        if let Some(story) = waits
            && let Some(event) = pending_events::waiting(&old.node, old.src, story.event).next()
        {
            let event = PendingEvent {
                event: story.event.to_owned(),
                days: read::scalar_u32(event, keys::DAYS, old.src).unwrap_or_default(),
            };
            pending_event::add(edit, country, &[event])?;
            carried.push(story.country_flag);
        }
        let counted = progress.and_then(|progress| {
            let block = old.node.find(keys::VARIABLES, old.src)?;
            Some(ScriptVariable {
                name: progress.variable.to_owned(),
                value: read::scalar_f64(block, progress.variable, old.src)?,
            })
        });
        if let Some(counted) = counted {
            let block = edit.entity()?.find(keys::VARIABLES, &edit.buf);
            let held = block.and_then(|b| read::scalar_f64(b, &counted.name, &edit.buf));
            if held.is_none_or(|held| held < counted.value) {
                variables::set(edit, &place::country::VARIABLES, &[counted])?;
            }
        }
        if let Some(block) = old.node.find(keys::FLAGS, old.src) {
            let carried = (carried.into_iter())
                .filter_map(|flag| Some((flag, flag_value(block.find(flag, old.src)?, old.src))))
                .collect();
            flags::add_missing(edit, carried, &place::country::FLAGS)?;
        }
    }
    saved.keep(doc, SavedTable::Leader, leader, *anchor)?;
    let edit = plan.edit_record(doc, *anchor)?;
    edit.set_scalar(&[keys::COUNTRY], country.to_string())?;
    // `release` takes the others.
    let envoy = node
        .find(keys::LOCATION, src)
        .filter(|location| !is_post(location, src));
    if let Some(location) = envoy {
        edit.bytes().remove_statement(location.span());
    }

    let counts_on = progress.and_then(|progress| progress.capital_deposit);
    let deposits = deposits::add_to_capital(plan, doc, country, counts_on.as_slice())?;

    let description = Message::new("ops.moved_leader")
        .arg("leader", moved.named)
        .arg("from", named_country(&s.graph, from))
        .arg("to", named_country(&s.graph, country));
    let undone = Message::new("ops.undid").arg("edit", description.clone());
    Ok(Planned {
        inverse: deposits::with_removals(&deposits, vec![saved.undoing(&description)], undone),
        description,
    })
}

/// A living leader of the save, and what a description calls them.
pub(crate) struct Leader<'d> {
    id: u32,
    found: Found<'d>,
    pub(crate) named: Message,
}

impl<'d> Leader<'d> {
    pub(crate) fn living(s: &'d Session, id: u32) -> Result<Self, OpError> {
        let found = live(&s.doc, SavedTable::Leader, id)?
            .filter(|found| !died(&found.node, found.src))
            .ok_or(OpError::UnknownEntity {
                table: SavedTable::Leader,
                id,
            })?;
        let name = leader_name(&found.node, found.src);
        Ok(Self {
            id,
            named: named_leader(&s.graph.names, &name, id),
            found,
        })
    }

    /// The country the leader names, when `holds` accepts it: a leader names the country whose
    /// `owned_leaders` or pool lists them.
    fn of_country(
        &self,
        doc: &Document,
        holds: impl Fn(&Node, &[u8]) -> bool,
    ) -> Result<Option<u32>, OpError> {
        let Some(id) = some_id(&self.found.node, keys::COUNTRY, self.found.src) else {
            return Ok(None);
        };
        let country = live(doc, SavedTable::Country, id)?;
        Ok(country
            .filter(|country| holds(&country.node, country.src))
            .map(|_| id))
    }

    fn owner(&self, doc: &Document) -> Result<u32, OpError> {
        self.of_country(doc, |node, src| {
            some_ids(node, keys::OWNED_LEADERS, src).contains(&self.id)
        })?
        .ok_or_else(|| kept(self.id, "errors.reason.no_leaders_empire"))
    }
}

fn kept(leader: u32, reason: &'static str) -> OpError {
    OpError::LeaderKept {
        leader,
        reason: Message::new(reason),
    }
}

/// Put `leader` last among the leaders of country `country`, which `edit` holds.
fn join(edit: &mut Edit, country: u32, leader: u32) -> Result<(), OpError> {
    let list = edit.entity()?.find(keys::OWNED_LEADERS, &edit.buf).cloned();
    let list = list.ok_or(OpError::NoOwnedLeaders(country))?;
    append_in(edit, &list, keys::OWNED_LEADERS, &[leader])
}

/// Take `leader` out of the country's pool, whose last leader takes the place left, as the game
/// keeps it. The list goes with its last id.
fn leave_pool(edit: &mut Edit, leader: u32) -> Result<(), OpError> {
    let Some(pool) = pool(edit.entity()?, &edit.buf).cloned() else {
        return Ok(());
    };
    let listed = items(edit, &pool);
    let place = listed.iter().find(|&&(id, _)| id == leader);
    if let (Some(&(_, place)), Some(&(last, _))) = (place, listed.last()) {
        if last != leader {
            edit.replace_span(place, last.to_string());
        }
        unlist_in(edit, &pool, &[last], Emptied::Drop);
    }
    Ok(())
}

/// Give back the slot an add took for `leader` at `anchor`, and the count of leaders made. One
/// a saved event target names leaves a tombstone, so that no later leader gets the id it names.
fn give_back(
    plan: &mut Plan,
    doc: &Document,
    saved: &mut Saved,
    leader: u32,
    anchor: Anchor,
) -> Result<(), OpError> {
    let highest = SlotTable::leaders(doc)?.next_appended() == (leader & SLOT_MASK) + 1;
    let targeted = event_targets::targets(doc)
        .iter()
        .any(|(_, target)| target.leader == Some(leader));
    if !targeted && (highest || alloc::tombstone_id(leader) != leader) {
        saved.keep(doc, SavedTable::Leader, leader, anchor)?;
        take_out(plan, doc, leader, anchor)?;
    } else {
        tombstone_all(plan, doc, saved, &[(SavedTable::Leader, leader, anchor)])?;
    }
    let counter = alloc::counter(doc, keys::LAST_CREATED_LEADER)?;
    if counter.last == leader {
        saved.keep_held(doc, SavedTable::LastCreatedLeader, 0)?;
        let last = last_made(doc, &counter, leader);
        counter.set(plan, doc, last)?;
    }
    Ok(())
}

/// The leader to call the last made once `leader` goes: the added one in the highest slot, else
/// the one the file held. An add takes the lowest dead slot, so after a dismissal a later one
/// may stand in a lower slot than an earlier one, and the count then names the earlier.
fn last_made(doc: &Document, counter: &Counter, leader: u32) -> u32 {
    doc.added()
        .entries(EntityKind::Leader)
        .map(|(id, _)| id)
        .filter(|&id| id != leader)
        .max_by_key(|id| id & SLOT_MASK)
        .unwrap_or_else(|| counter.loaded(doc))
}

/// Refuse a leader whose words, numbers or level a save cannot hold.
pub(crate) fn check_new(leader: &NewLeader) -> Result<(), OpError> {
    check_words(&leader.name)?;
    let one = |what, text| (what, Some(text));
    for (what, text) in [
        one("errors.what.leader_class", &leader.class),
        one("errors.what.portrait", &leader.portrait),
        ("errors.what.leader_gender", leader.gender.as_ref()),
        ("errors.what.leader_tier", leader.tier.as_ref()),
        ("errors.what.leader_ethic", leader.ethic.as_ref()),
        ("errors.what.leader_job", leader.job.as_ref()),
        ("errors.what.leader_job", leader.background_stratum.as_ref()),
        (
            "errors.what.leader_description",
            leader.custom_description.as_ref(),
        ),
        (
            "errors.what.leader_description",
            leader.custom_catch_phrase.as_ref(),
        ),
        (
            "errors.what.portrait",
            leader.design.as_ref().map(|design| &design.portrait),
        ),
    ] {
        if let Some(text) = text {
            check_text(what, text, Form::Bare)?;
        }
    }
    for key in &leader.traits {
        check_trait(key)?;
    }
    for flag in &leader.flags {
        check_text("errors.what.flag", flag, Form::Bare)?;
    }
    if leader.level == 0 {
        return Err(OpError::ZeroLeaderLevel);
    }
    check_fits("errors.what.leader_level", i64::from(leader.level))?;
    check_fits("errors.what.leader_age", i64::from(leader.age))
}

/// Refuse a leader of a species, or from a planet or a ship, the save does not hold.
fn check_origin(doc: &Document, leader: &NewLeader) -> Result<(), OpError> {
    if species_row(doc, leader.species).is_none() {
        return Err(OpError::UnknownSpecies(leader.species));
    }
    let unknown = match leader.background {
        Some(LeaderBackground::Planet { planet }) => {
            (SavedTable::Planet, planet, OpError::UnknownPlanet(planet))
        }
        Some(LeaderBackground::Ship { ship }) => {
            let table = SavedTable::Ship;
            (table, ship, OpError::UnknownEntity { table, id: ship })
        }
        None => return Ok(()),
    };
    match live(doc, unknown.0, unknown.1)? {
        Some(_) => Ok(()),
        None => Err(unknown.2),
    }
}

/// Refuse a name with an empty part, or one that cannot be quoted.
fn check_words(name: &NameTemplate) -> Result<(), OpError> {
    check_text("errors.what.name", &name.key, Form::Quoted)?;
    for variable in &name.variables {
        check_text("errors.what.name_variable", &variable.name, Form::Quoted)?;
        check_words(&variable.value)?;
    }
    Ok(())
}
