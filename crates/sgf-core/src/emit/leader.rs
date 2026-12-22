//! A new leader's `leaders` entry, in the shape and key order the game writes one it makes.

use super::{Lines, quoted};
use crate::date::GameDate;
use crate::keys;
use crate::projections::name::NameTemplate;
use crate::views::leader_roster::{LeaderBackground, NewLeader};
use crate::views::leaders::LeaderDesign;

const DEFAULT_TIER: &str = "leader_tier_default";

/// Leader `id`, made by `country` on the day `today`, whose entry `indent` starts and which ends
/// its line.
pub(crate) fn leader_entry(
    indent: &[u8],
    id: u32,
    country: u32,
    today: GameDate,
    leader: &NewLeader,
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
    w.text(1, keys::JOB, leader.job.as_deref());
    let stratum = leader.background_stratum.as_deref();
    w.text(1, keys::BACKGROUND_STRATUM, stratum);
    w.text(1, keys::ETHIC, leader.ethic.as_deref());
    let (kind, reference) = match leader.background {
        Some(LeaderBackground::Planet { planet }) => (keys::PLANET, planet),
        Some(LeaderBackground::Ship { ship }) => (keys::SHIP, ship),
        None => (keys::PLANET, crate::NULL_ID),
    };
    w.open(1, keys::BACKGROUND_PLANET);
    w.pair(2, keys::TYPE, kind);
    w.pair(2, keys::REFERENCE, &reference.to_string());
    w.close(1);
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

impl Lines {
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
