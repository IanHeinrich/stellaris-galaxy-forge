//! Which paragons a save has: named leaders the game's scripts make once.

use std::collections::BTreeMap;

use crate::cst::Node;
use crate::document::Document;
use crate::entity::facts::leader::{died, owned_text, row};
use crate::entity::facts::reference;
use crate::entity::views::EntityKind;
use crate::format::save::added::rows;
use crate::format::save::event_targets;
use crate::keys;
use crate::ops::SavedTable;
use crate::projections::galaxy::ProjectionError;
use crate::projections::read;
use crate::views::leader_roster::{ParagonHints, ParagonPresence};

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
