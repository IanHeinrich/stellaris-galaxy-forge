//! A new leader's `leaders` entry and a paragon's `species_db` row, in the shape and key order
//! the game writes those it makes.

use super::{Lines, quoted};
use crate::date::GameDate;
use crate::entity::facts::leader::{DEFAULT_FLAGS, IMMORTAL};
use crate::keys;
use crate::ops::NewLeader;
use crate::projections::name::{NameTemplate, NameVariable};
use crate::views::leader_roster::{LeaderBackground, NewSpecies};
use crate::views::leaders::LeaderDesign;

pub const DEFAULT_TIER: &str = "leader_tier_default";
/// The name of every species the game's scripts make for a paragon.
const UNKNOWN: &str = "UNKNOWN";
/// A variable each paragon the scripts make has.
pub const PENDING_TRAITS: &str = "leader_pending_negative_traits_unmodified";

/// What a paragon's entry says beside what a [`NewLeader`] has.
#[derive(Clone, Copy)]
pub(crate) struct ParagonLines {
    pub immortal: bool,
    pub event_leader: bool,
    pub hide_age: bool,
}

impl ParagonLines {
    /// The bits of `leader_flags`, which the game leaves out for a paragon with none of these.
    fn leader_flags(self) -> Option<u32> {
        const EVENT_LEADER: u32 = 1;
        const HIDE_AGE: u32 = 4;
        let bit = |on: bool, bit| if on { bit } else { 0 };
        let bits = bit(self.event_leader, EVENT_LEADER)
            + bit(self.immortal, IMMORTAL)
            + bit(self.hide_age, HIDE_AGE);
        match bits {
            0 => None,
            bits => Some(DEFAULT_FLAGS + bits),
        }
    }
}

/// Leader `id`, made by `country` on the day `today`, whose entry `indent` starts and which ends
/// its line; a paragon's has the lines `paragon` says.
pub(crate) fn leader_entry(
    indent: &[u8],
    id: u32,
    country: u32,
    today: GameDate,
    leader: &NewLeader,
    paragon: Option<ParagonLines>,
) -> Vec<u8> {
    let mut w = Lines::new(indent);
    w.open(0, &id.to_string());
    w.leader_name(1, &leader.name);
    w.pair(1, keys::SPECIES, &leader.species.to_string());
    w.pair(1, keys::PORTRAIT, &quoted(&leader.portrait));
    w.bare(1, keys::GENDER, leader.gender.as_deref());
    w.pair(1, keys::COUNTRY, &country.to_string());
    w.pair(1, keys::CREATOR, &country.to_string());
    w.pair(1, keys::CLASS, &quoted(&leader.class));
    let tier = leader.tier.as_deref().unwrap_or(DEFAULT_TIER);
    w.pair(1, keys::TIER, &quoted(tier));
    if let Some(flags) = paragon.and_then(ParagonLines::leader_flags) {
        w.pair(1, keys::LEADER_FLAGS, &flags.to_string());
    }
    let date = quoted(&today.to_string());
    w.date(1, keys::DATE, &date);
    w.date(1, keys::RECRUITMENT_DATE, &date);
    w.pair(1, keys::AGE, &leader.age.to_string());
    if !leader.flags.is_empty() {
        w.open(1, keys::FLAGS);
        for flag in &leader.flags {
            w.pair(2, flag, &today.hours().to_string());
        }
        w.close(1);
    }
    if paragon.is_some() {
        w.open(1, keys::VARIABLES);
        w.pair(2, PENDING_TRAITS, "1");
        w.close(1);
    }
    w.text(1, keys::JOB, leader.job.as_deref());
    let stratum = leader.background_stratum.as_deref();
    w.text(1, keys::BACKGROUND_STRATUM, stratum);
    w.text(1, keys::ETHIC, leader.ethic.as_deref());
    w.background(1, keys::BACKGROUND_PLANET, leader.background);
    let description = leader.custom_description.as_deref();
    w.text(1, keys::CUSTOM_DESCRIPTION, description);
    let phrase = leader.custom_catch_phrase.as_deref();
    w.text(1, keys::CUSTOM_CATCH_PHRASE, phrase);
    if let Some(design) = &leader.design {
        w.design(1, leader, design);
    }
    for key in &leader.traits {
        w.pair(1, keys::TRAITS, &quoted(key));
    }
    w.pair(1, keys::LEVEL, &leader.level.to_string());
    w.pair(1, keys::BONUS_SKILL_LEVEL, "0");
    w.close(0);
    w.into_bytes()
}

/// Species `id`, the one of a paragon who looks as `portrait` does.
pub(crate) fn species_entry(
    indent: &[u8],
    id: u32,
    species: &NewSpecies,
    portrait: &str,
) -> Vec<u8> {
    let named = |key: &str| NameTemplate {
        key: key.to_owned(),
        ..NameTemplate::default()
    };
    let adjective = NameTemplate {
        variables: vec![NameVariable {
            name: keys::ADJECTIVE.to_owned(),
            value: named(UNKNOWN),
        }],
        ..named("%ADJECTIVE%")
    };
    let mut w = Lines::new(indent);
    w.open(0, &id.to_string());
    w.text(1, keys::NAME_LIST, species.name_list.as_deref());
    for (key, name) in [(keys::NAME, named(UNKNOWN)), (keys::ADJECTIVE, adjective)] {
        w.line(1, &format!("{key}="));
        w.name(1, &name);
    }
    w.pair(1, keys::CLASS, &quoted(&species.class));
    w.pair(1, keys::PORTRAIT, &quoted(portrait));
    if !species.traits.is_empty() {
        w.open(1, keys::TRAITS);
        for key in &species.traits {
            w.pair(2, keys::TRAIT, &quoted(key));
        }
        w.close(1);
    }
    w.background(1, keys::HOME_PLANET, None);
    w.pair(1, keys::GENDER, "not_set");
    w.close(0);
    w.into_bytes()
}

impl Lines {
    /// What `key` says someone comes from; `None` for the null planet.
    fn background(&mut self, depth: usize, key: &str, from: Option<LeaderBackground>) {
        let (kind, reference) = match from {
            Some(LeaderBackground::Planet { planet }) => (keys::PLANET, planet),
            Some(LeaderBackground::Ship { ship }) => (keys::SHIP, ship),
            None => (keys::PLANET, crate::NULL_ID),
        };
        self.open(depth, key);
        self.pair(depth + 1, keys::TYPE, kind);
        self.pair(depth + 1, keys::REFERENCE, &reference.to_string());
        self.close(depth);
    }

    fn leader_name(&mut self, depth: usize, name: &NameTemplate) {
        self.open(depth, keys::NAME);
        self.line(depth + 1, &format!("{}=", keys::FULL_NAMES));
        self.name(depth + 1, name);
        self.pair(depth + 1, keys::USE_FULL_REGNAL_NAME, "yes");
        self.close(depth);
    }

    /// The look, which repeats the leader's name, gender and class.
    fn design(&mut self, depth: usize, leader: &NewLeader, design: &LeaderDesign) {
        self.open(depth, keys::DESIGN);
        self.bare(depth + 1, keys::GENDER, leader.gender.as_deref());
        self.leader_name(depth + 1, &leader.name);
        self.pair(depth + 1, keys::PORTRAIT, &quoted(&design.portrait));
        for (key, index) in [
            (keys::TEXTURE, design.texture),
            (keys::ATTACHMENT, design.attachment),
            (keys::CLOTHES, design.clothes),
        ] {
            if let Some(index) = index {
                self.pair(depth + 1, key, &index.to_string());
            }
        }
        self.pair(depth + 1, keys::LEADER_CLASS, &quoted(&leader.class));
        self.close(depth);
    }

    fn bare(&mut self, depth: usize, key: &str, value: Option<&str>) {
        if let Some(value) = value {
            self.pair(depth, key, value);
        }
    }

    fn text(&mut self, depth: usize, key: &str, value: Option<&str>) {
        self.bare(depth, key, value.map(quoted).as_deref());
    }
}
