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

/// Where the save has the paragon each of `hints` tells.
///
/// The script that offers one makes a template, which stays when a country hires a copy of it.
/// The copy alone stands in an `owned_leaders`, while the template has the description too.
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
                && countries.owns(doc, country, leader)
            {
                return ParagonPresence::Alive { country, leader };
            }
        }
        let served = |person: &Person| {
            person.died && (person.country.is_some() || person.flagged(&hint.flags))
        };
        let gone = target.is_some() && named.is_none();
        match gone || matching.into_iter().any(|(_, person)| served(person)) {
            true => ParagonPresence::Gone,
            false => ParagonPresence::Absent,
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

    /// Whether they have the description or the flags of `hint`. Several people may share a
    /// flag, so one of another description has to be someone else.
    fn is(&self, hint: &ParagonHints) -> bool {
        match (&self.description, &hint.custom_description) {
            (Some(own), Some(sought)) => own == sought,
            _ => self.flagged(&hint.flags),
        }
    }

    fn flagged(&self, flags: &[String]) -> bool {
        !flags.is_empty() && flags.iter().all(|flag| self.flags.contains(flag))
    }
}

/// The leaders each country asked about owns.
#[derive(Default)]
struct Countries(BTreeMap<u32, Vec<u32>>);

impl Countries {
    fn owns(&mut self, doc: &Document, country: u32, leader: u32) -> bool {
        let owned = self.0.entry(country).or_insert_with(|| {
            row(doc, SavedTable::Country, country)
                .map(|found| read::ids(&found.node, keys::OWNED_LEADERS, found.src))
                .unwrap_or_default()
        });
        owned.contains(&leader)
    }
}
