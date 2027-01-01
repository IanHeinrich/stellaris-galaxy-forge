//! What the technologies window says of the chance that the next options the game deals an empire
//! hold a technology.

use serde::{Deserialize, Serialize};
use sgf_core::ops::ResearchArea;
use sgf_core::views::technologies::EmpireTechnologies;
use ts_rs::TS;

use crate::GameData;
use crate::condition::Condition;
use crate::empires::technology_chances::{Entrant, Odds, odds, tier_factor};
use crate::empires::technology_offers::{Barred, Researcher, finished};
use crate::registries::technologies::TechnologyDef;
use crate::views::technologies::{TechnologyStanding, TechnologyStatus};

/// Where "very unlikely", "unlikely" and "some chance" end. In 378 deals of the unmodded game,
/// estimates up to [`LIKELY`] came true as often as they said, and those above it less often, so
/// from there on only the word is right.
const VERY_UNLIKELY: f64 = 0.025;
const UNLIKELY: f64 = 0.2;
const LIKELY: f64 = 0.45;
/// The steps a percentage is given in, and the widest range still worth giving.
const STEP: u32 = 5;
const WIDEST: u32 = 20;

/// How much a modifier has to change a weight to be worth a [`ChanceReason`].
const MUCH: f64 = 1.5;
const MOST_REASONS: usize = 3;

/// Forge's estimate of how likely a technology is among the next options of its area.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ChanceView {
    pub estimate: TechnologyChance,
    /// What makes it much more or less likely for this empire, the strongest first.
    pub reasons: Vec<ChanceReason>,
}

/// A percentage where it was seen to hold, and a word elsewhere: at high chances, and with mods'
/// technologies in the area.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum TechnologyChance {
    About {
        percent: u32,
    },
    Between {
        least: u32,
        most: u32,
    },
    VeryUnlikely,
    Unlikely,
    SomeChance,
    Likely,
    /// It depends too much on conditions Forge can't read.
    Unread,
}

/// Something the empire has, or for no `with` lacks, that makes a technology more or less likely.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ChanceReason {
    pub more: bool,
    pub with: bool,
    /// Its localised name.
    pub name: String,
}

impl TechnologyChance {
    fn of(Odds { least, most }: Odds, only_words: bool) -> Self {
        let word = (Self::word(least) == Self::word(most)).then(|| Self::word(least));
        let edge = matches!(word, Some(Self::VeryUnlikely | Self::Likely));
        if only_words || edge || most >= LIKELY {
            return word.unwrap_or(Self::Unread);
        }
        let percent = |chance: f64| (chance * 100.0 / f64::from(STEP)).round() as u32 * STEP;
        match (percent(least), percent(most)) {
            (least, most) if most - least <= STEP => Self::About {
                percent: least.max(STEP),
            },
            (least, most) if most - least <= WIDEST => Self::Between { least, most },
            _ => word.unwrap_or(Self::Unread),
        }
    }

    fn word(chance: f64) -> Self {
        match chance {
            c if c < VERY_UNLIKELY => Self::VeryUnlikely,
            c if c < UNLIKELY => Self::Unlikely,
            c if c < LIKELY => Self::SomeChance,
            _ => Self::Likely,
        }
    }
}

impl GameData {
    /// Put in `standings`, those of every technology in order, the chance of each the next options
    /// can hold. `areas` is the area each is in to the empire.
    ///
    /// The save holds no count of the options an empire gets, so it is taken to be the most any
    /// area lists now, those always there left out, as they come on top.
    pub(super) fn estimate_chances(
        &self,
        empire: &Researcher<'_>,
        research: &EmpireTechnologies,
        areas: &[ResearchArea],
        standings: &mut [TechnologyStanding],
    ) {
        let defs = &self.empires.technologies;
        let deal = self.empires.technology_deal;
        let dealt = |options: &Vec<String>| {
            let kept = |key: &&String| !research.kept_on_offer.contains(key);
            options.iter().filter(kept).count()
        };
        let options = (research.areas.iter().map(|area| dealt(&area.options)))
            .max()
            .filter(|most| *most > 0)
            .unwrap_or(deal.options as usize);
        for area in ResearchArea::ALL {
            let here = || (defs.iter().enumerate()).filter(|(at, _)| areas[*at] == area);
            let modded = here().any(|(_, def)| self.layout.mod_of(&def.source).is_some());
            let (places, entrants): (Vec<usize>, Vec<Entrant>) = here()
                .filter_map(|(at, def)| {
                    let entrant = self.entrant(def, standings[at].status, empire, deal.previous)?;
                    Some((at, entrant))
                })
                .unzip();
            for (at, odds) in places.into_iter().zip(odds(&entrants, options)) {
                if let Ok(out) = std::env::var("SGF_DEBUG_CHANCES") {
                    use std::io::Write;
                    writeln!(
                        std::fs::OpenOptions::new()
                            .create(true)
                            .append(true)
                            .open(out)
                            .unwrap(),
                        "{} {:?} {} {:?} {} {} {}",
                        defs.at(at).unwrap().key,
                        area,
                        options,
                        standings[at].status,
                        odds.least,
                        odds.least,
                        odds.most
                    )
                    .unwrap();
                }
                if standings[at].status == TechnologyStatus::CanBeOffered {
                    standings[at].chance = Some(ChanceView {
                        estimate: TechnologyChance::of(odds, modded),
                        reasons: (defs.at(at))
                            .map(|def| self.chance_reasons(def, empire))
                            .unwrap_or_default(),
                    });
                }
            }
        }
    }

    /// What `def` weighs in the next deal; `None` for one that is not in it.
    fn entrant(
        &self,
        def: &TechnologyDef,
        status: TechnologyStatus,
        empire: &Researcher<'_>,
        previous: f64,
    ) -> Option<Entrant> {
        let (least, most) = def.weight.as_ref()?.range(empire);
        // The next deal comes once the one researched now is done.
        let again = || !finished(def, empire.level(&def.key) + 1);
        let times = match status {
            TechnologyStatus::CanBeOffered | TechnologyStatus::MayBeOffered => 1.0,
            TechnologyStatus::OnOffer => previous,
            TechnologyStatus::Researching if again() => previous,
            _ => return None,
        };
        let times = match self.empires.technology_tiers.get(&def.tier.to_string()) {
            Some(tier) => times * tier_factor(&tier.weight, &self.empires.technologies, empire),
            None => times,
        };
        let sure = status != TechnologyStatus::MayBeOffered;
        Some(Entrant {
            least: if sure { least.max(0.0) * times } else { 0.0 },
            most: most.max(0.0) * times,
        })
    }

    /// What the empire has or lacks that changes the weight of `def` much, and that the game has a
    /// name for.
    fn chance_reasons(&self, def: &TechnologyDef, empire: &Researcher<'_>) -> Vec<ChanceReason> {
        let mut found: Vec<(f64, ChanceReason)> = Vec::new();
        for modifier in def.weight.iter().flat_map(|weight| &weight.modifiers) {
            let factor = (modifier.factor).filter(|f| *f >= MUCH || (*f > 0.0 && *f <= 1.0 / MUCH));
            let Some(factor) = factor.filter(|_| modifier.when.evaluate(empire) == Some(true))
            else {
                continue;
            };
            // Why it holds is why its opposite does not.
            let why = empire.barred(&Condition::Not(Box::new(modifier.when.clone())));
            let (with, key) = match why.as_slice() {
                [Barred::Has(key)] => (true, key),
                [Barred::Lacks(keys)] if keys.len() == 1 => (false, &keys[0]),
                _ => continue,
            };
            let Some(name) = self.loc.name(key) else {
                continue;
            };
            let reason = ChanceReason {
                more: factor > 1.0,
                with,
                name,
            };
            if !found.iter().any(|(_, told)| *told == reason) {
                found.push((factor.ln().abs(), reason));
            }
        }
        found.sort_by(|(a, _), (b, _)| b.total_cmp(a));
        (found.into_iter().map(|(_, reason)| reason))
            .take(MOST_REASONS)
            .collect()
    }
}
