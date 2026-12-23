//! Which paragons a save has: named leaders the game's scripts make once.

use std::collections::BTreeMap;

use crate::cst::Node;
use crate::document::Document;
use crate::entity::facts::leader::{died, owned_text, row};
use crate::entity::facts::reference;
use crate::entity::views::EntityKind;
use crate::format::save::added::rows;
use crate::format::save::write::restore::Found;
use crate::format::save::{event_chains, event_targets, pending_events};
use crate::keys;
use crate::ops::SavedTable;
use crate::projections::galaxy::ProjectionError;
use crate::projections::read;
use crate::views::leader_roster::{ParagonHints, ParagonPresence, ParagonStory};

/// The type of the hidden country a script makes a template in, which no empire has.
const HIDDEN: &str = "faction";

/// A story the game starts from a trait of the leader it is about, however they joined.
pub struct TraitStory {
    pub trait_key: &'static str,
    /// The flags of an empire each start of it looks for, which stop it. The game sets one as
    /// that start fires.
    pub country_flags: [&'static str; 3],
    /// The flag of the galaxy that keeps the game from offering the leader again.
    pub global_flag: &'static str,
}

/// The stories a leader added without theirs would start halfway. Ships entering a system look
/// for Keides' trait, and fire one of three events of his story for the empire he serves.
const TRAIT_STORIES: [TraitStory; 1] = [TraitStory {
    trait_key: "leader_trait_legendary_far_from_home",
    country_flags: [
        "leader_visited_1st_system",
        "leader_visited_2nd_system",
        "leader_visited_3rd_system",
    ],
    global_flag: "frozen_legendary_leader_found",
}];

/// The story the game starts from one of `traits`.
pub fn trait_story<T: AsRef<str>>(traits: &[T]) -> Option<&'static TraitStory> {
    TRAIT_STORIES
        .iter()
        .find(|story| traits.iter().any(|key| key.as_ref() == story.trait_key))
}

/// How far a leader with a trait has come, which the empire they serve holds.
pub(crate) struct TraitProgress {
    trait_key: &'static str,
    /// The flag the hire sets, which the events that count further can ask for.
    pub country_flag: &'static str,
    /// The variable that counts.
    pub variable: &'static str,
    /// The deposit on the empire's capital whose effects grow by the count, where the trait's own
    /// don't.
    pub capital_deposit: Option<&'static str>,
}

const TRAIT_PROGRESS: [TraitProgress; 3] = [
    TraitProgress {
        trait_key: "leader_trait_nomadic_revenant",
        country_flag: "hired_nomadic_revenant",
        variable: "revenant_oath",
        capital_deposit: None,
    },
    TraitProgress {
        trait_key: "leader_trait_nomadic_caregiver",
        country_flag: "hired_nomadic_caregiver",
        variable: "caregiver_contracts_completed",
        capital_deposit: None,
    },
    TraitProgress {
        trait_key: "leader_trait_nomadic_champion",
        country_flag: "hired_nomadic_champion",
        variable: "champion_trophies_collected",
        capital_deposit: Some("d_trophy_hall"),
    },
];

/// What the empire of a leader with the traits `traits` holds of how far they have come.
pub(crate) fn trait_progress(traits: &[&str]) -> Option<&'static TraitProgress> {
    TRAIT_PROGRESS
        .iter()
        .find(|progress| traits.contains(&progress.trait_key))
}

/// A story the hire starts by an event it leaves waiting on the empire.
pub struct EventStory {
    pub story: ParagonStory,
    /// The leader flag its scripts find the leader by.
    pub leader_flag: &'static str,
    pub event: &'static str,
    /// The flag the hire sets on the empire beside the event.
    pub country_flag: &'static str,
    /// The game takes that flag off the empire when the leader dies.
    pub flag_ends_with_them: bool,
    /// The flags of an empire that has had the story. A next one would never end, or leave
    /// `country_flag` behind when the leader dies.
    pub told_flags: &'static [&'static str],
    /// The event chain it opens. A second one would mark the same places again.
    pub chain: Option<&'static str>,
}

/// The stories an add starts. Their events need the leader's flag and target, the empire's flag
/// and its capital and nothing else the hire makes, which cannot be told from a script.
const EVENT_STORIES: [EventStory; 2] = [
    EventStory {
        story: ParagonStory::Sero,
        leader_flag: "nomadic_naturalist",
        event: "nomads.1522",
        country_flag: "hired_nomadic_naturalist",
        flag_ends_with_them: false,
        told_flags: &[],
        chain: None,
    },
    EventStory {
        story: ParagonStory::Seralune,
        leader_flag: "nomadic_princess",
        event: "nomads.1585",
        country_flag: "hired_nomadic_princess",
        flag_ends_with_them: true,
        told_flags: &["princess_poi_every_memory", "princess_can_die"],
        chain: Some("nomadic_princess_chain"),
    },
];

/// The story an add can start of a leader with the leader flags `flags`.
pub fn event_story<T: AsRef<str>>(flags: &[T]) -> Option<&'static EventStory> {
    EVENT_STORIES
        .iter()
        .find(|story| flags.iter().any(|flag| flag.as_ref() == story.leader_flag))
}

/// Whether `story` can start for country `id`. The events of both act on the capital, and without
/// one Seralune's would never end.
pub fn story_can_start(doc: &Document, id: u32, story: &EventStory) -> bool {
    let Some(country) = row(doc, SavedTable::Country, id) else {
        return false;
    };
    let (node, src) = (&country.node, country.src);
    let told = read::flags(node, src).any(|flag| story.told_flags.contains(&flag));
    let open = (story.chain).is_some_and(|chain| event_chains::is_open(node, src, chain));
    pending_events::module(node, src).is_some()
        && reference(node, keys::CAPITAL, src)
            .is_some_and(|capital| row(doc, SavedTable::Colony, capital).is_some())
        && !told
        && !open
}

/// The stories of the leaders `leaving` country `id` that no leader who stays there shares.
pub(crate) fn stories_leaving(
    doc: &Document,
    id: u32,
    leaving: &[u32],
) -> Vec<&'static EventStory> {
    let flagged = |leader: u32, story: &EventStory| {
        row(doc, SavedTable::Leader, leader)
            .is_some_and(|l| read::flags(&l.node, l.src).any(|flag| flag == story.leader_flag))
    };
    let shared = |ids: &[u32], story| ids.iter().any(|&leader| flagged(leader, story));
    let theirs = EVENT_STORIES.iter().filter(|s| shared(leaving, s));
    let owned = |country: Found| read::ids(&country.node, keys::OWNED_LEADERS, country.src);
    let mut staying = (row(doc, SavedTable::Country, id).map(owned)).unwrap_or_default();
    staying.retain(|leader| !leaving.contains(leader));
    theirs.filter(|story| !shared(&staying, story)).collect()
}

/// Whether moving leader `leader` from country `from` to `to` ends a story that waits for them,
/// because it can't start there.
pub fn move_leaves_story(doc: &Document, leader: u32, from: u32, to: u32) -> bool {
    let Some(old) = row(doc, SavedTable::Country, from).filter(|_| from != to) else {
        return false;
    };
    let waits = |event| {
        pending_events::waiting(&old.node, old.src, event)
            .next()
            .is_some()
    };
    stories_leaving(doc, from, &[leader])
        .into_iter()
        .any(|story| waits(story.event) && !story_can_start(doc, to, story))
}

/// Where the save has the paragon each of `hints` tells.
///
/// The script that offers one makes a template, which stays when a country hires a copy of it.
/// The template has the description too, and some are owned, by a country of type [`HIDDEN`].
/// The flags are the copy's alone, but a few paragons have none.
pub(crate) fn presence(
    doc: &Document,
    hints: &[ParagonHints],
) -> Result<Vec<ParagonPresence>, ProjectionError> {
    let targets: BTreeMap<String, u32> = event_targets::targets(doc)
        .into_iter()
        .filter_map(|(_, target)| Some((target.name, target.leader?)))
        .collect();
    let mut countries = Countries::default();
    let people: BTreeMap<u32, Person> = rows(doc, EntityKind::Leader.into())?
        .into_iter()
        .map(|row| (row.id, Person::read(&row.node, row.src)))
        .collect();
    let found = hints.iter().map(|hint| {
        let target = hint
            .event_target
            .as_ref()
            .and_then(|name| targets.get(name));
        let named = target.and_then(|id| people.get_key_value(id));
        let matching = people.iter().filter(|(_, person)| person.is(hint));
        for (&leader, person) in named.into_iter().chain(matching.clone()) {
            if let Some(country) = person.country.filter(|_| !person.died)
                && countries.serves(doc, country, leader)
            {
                return ParagonPresence::Alive { country, leader };
            }
        }
        let gone = target.is_some() && named.is_none()
            || matching
                .filter(|(_, person)| person.died)
                .any(|(_, person)| {
                    match person.country.and_then(|id| countries.read(doc, id)) {
                        Some(country) => country.is_empire(),
                        // The game may take the country off one who died in service.
                        None => person.flagged(&hint.flags),
                    }
                });
        if gone {
            ParagonPresence::Gone
        } else {
            ParagonPresence::Absent
        }
    });
    Ok(found.collect())
}

/// What a leader's entry says of who they are.
struct Person {
    /// A candidate for hire has one too.
    country: Option<u32>,
    died: bool,
    flags: Vec<String>,
    description: Option<String>,
}

impl Person {
    fn read(node: &Node, src: &[u8]) -> Self {
        Self {
            country: reference(node, keys::COUNTRY, src),
            died: died(node, src),
            flags: read::flags(node, src).map(str::to_owned).collect(),
            description: owned_text(node, keys::CUSTOM_DESCRIPTION, src),
        }
    }

    /// Whether they are who `hint` tells. Its flags decide where it has any, as the game's
    /// template has the same description; but paragons may share a flag, so one of another
    /// description is someone else.
    fn is(&self, hint: &ParagonHints) -> bool {
        let described = self
            .description
            .as_ref()
            .zip(hint.custom_description.as_ref());
        let same = described.map(|(own, sought)| own == sought);
        match hint.flags.is_empty() {
            true => same == Some(true),
            false => self.flagged(&hint.flags) && same != Some(false),
        }
    }

    fn flagged(&self, flags: &[String]) -> bool {
        !flags.is_empty() && flags.iter().all(|flag| self.flags.contains(flag))
    }
}

/// The countries of the save asked about, `None` for one it lacks.
#[derive(Default)]
struct Countries(BTreeMap<u32, Option<Country>>);

struct Country {
    kind: String,
    leaders: Vec<u32>,
}

impl Country {
    fn is_empire(&self) -> bool {
        self.kind != HIDDEN
    }
}

impl Countries {
    fn read(&mut self, doc: &Document, id: u32) -> Option<&Country> {
        let read = || {
            let found = row(doc, SavedTable::Country, id)?;
            Some(Country {
                kind: read::text(&found.node, keys::TYPE, found.src),
                leaders: read::ids(&found.node, keys::OWNED_LEADERS, found.src),
            })
        };
        self.0.entry(id).or_insert_with(read).as_ref()
    }

    /// Whether leader `leader` serves country `id`.
    fn serves(&mut self, doc: &Document, id: u32, leader: u32) -> bool {
        self.read(doc, id)
            .is_some_and(|country| country.is_empire() && country.leaders.contains(&leader))
    }
}
