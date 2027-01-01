//! What the technologies window shows: every technology of the install, and how each stands for
//! one empire.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use sgf_core::entity::{self, EntityError};
use sgf_core::ops::ResearchArea;
use sgf_core::session::Session;
use sgf_core::views::technologies::EmpireTechnologies;
use ts_rs::TS;

use crate::GameData;
use crate::empires::technology_chances::Circumstances;
use crate::empires::technology_givers;
use crate::empires::technology_offers::{Barred, Founders, Researcher, Web, finished, researched};
use crate::generate::layouts::SaveFacts;
use crate::loc::localisation::Localisation;
use crate::registries::technologies::{Repeats, TechnologyDef, TechnologySwap};
use crate::registries::technology_unlocks;
use crate::views::technology_chances::ChanceView;
use crate::views::technology_gifts::{EffectView, UnlockView};
use crate::views::technology_givers::GiverView;

const ICONS: &str = "gfx/interface/icons/technologies";
/// The ends of the keys the game names a technology by for some empires.
const OTHER_NAMES: [&str; 2] = ["_machine_intelligence", "_gestalt"];

/// A technology of the install.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TechnologyView {
    pub key: String,
    /// Its localised name, or the key made readable.
    pub name: String,
    /// What the game calls it for some empires, such as a machine intelligence.
    pub other_names: Vec<String>,
    pub description: Option<String>,
    /// An `icon:` or `sprite:` texture key; `None` when the install has no icon for it.
    pub icon: Option<String>,
    pub area: ResearchArea,
    /// The name of its category, such as Voidcraft.
    pub category: String,
    /// An `icon:` or `sprite:` texture key.
    pub category_icon: Option<String>,
    pub tier: u32,
    /// The points it takes before the galaxy's settings and the empire's size change them.
    pub cost: Option<f64>,
    /// Whether it can be researched again and again.
    pub repeatable: bool,
    /// The most times it can be researched; `None` for no limit.
    pub most: Option<u32>,
    pub rare: bool,
    pub dangerous: bool,
    /// What it needs: of each group, any one.
    pub requires: Vec<Vec<String>>,
    pub unlocks: Vec<UnlockView>,
    pub effects: Vec<EffectView>,
    /// What can give it, the most first, for one the game never deals; empty where Forge finds
    /// nothing that does.
    pub givers: Vec<GiverView>,
    /// How many more can than `givers` names.
    pub more_givers: u32,
    /// The mod whose file defines it; `None` for the base game.
    pub source: Option<String>,
}

/// What an empire has researched, and how every technology of the install stands for it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ResearchView {
    pub held: EmpireTechnologies,
    /// One for each of the install's technologies, in the same order; empty without game data.
    pub standings: Vec<TechnologyStanding>,
    pub tiers: Vec<TierView>,
}

/// How far an empire is towards a tier of one area.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TierView {
    pub area: ResearchArea,
    pub tier: u32,
    /// How many technologies of the tier below open it, and how many of them the empire has.
    pub needs: u32,
    pub has: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TechnologyStanding {
    /// What the technology is to this empire, where that is not what it is to most.
    pub shown_as: Option<ShownAs>,
    /// Whether the empire started with it, and the game gives it back as a save loads.
    pub starting: bool,
    pub status: TechnologyStatus,
    /// Why the game leaves the empire out of it, whatever its status.
    pub barred: Vec<TechnologyBar>,
    /// The conditions that decide whether the empire can have it which the save does not answer,
    /// as the files write them.
    pub unread: Vec<String>,
    /// The places of those to research before it, first to last.
    pub needs: Vec<u32>,
    /// The places of those the empire has that would be left without what they need if it went.
    pub dependents: Vec<u32>,
    /// How likely it is among the next options the game deals; `None` where that isn't a question.
    pub chance: Option<ChanceView>,
}

/// The technology some empires see in place of another, such as those with biological ships.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ShownAs {
    pub name: String,
    pub description: Option<String>,
    pub icon: Option<String>,
    pub area: ResearchArea,
    pub category: String,
    pub category_icon: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum TechnologyStatus {
    Researched,
    Researching,
    /// Among the options the empire can pick from now.
    OnOffer,
    /// Always among its options, until it is researched.
    KeptOnOffer,
    /// The next options the game deals can hold it.
    CanBeOffered,
    NeedsOthers,
    TierLocked,
    /// The game leaves the empire out of it.
    CantBeOffered,
    /// It depends on something the save does not answer.
    MayBeOffered,
    /// Its chance is zero as the empire is now.
    NoChance,
    /// The game never deals it; an event or the like gives it.
    FromEvents,
    /// The same, or the debris of ships.
    FromEventsOrDebris,
    /// It needs a technology the install does not define.
    NeedsMod,
}

/// Why an empire is left out of a technology, its names localised.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum TechnologyBar {
    /// It needs one of these.
    Needs { names: Vec<String> },
    /// It can't have this.
    Excludes { name: String },
    /// Only an empire aboard arkships can have it.
    NomadsOnly,
    /// No empire aboard arkships can have it.
    NoNomads,
    /// Only an empire with this kind of ship can have it, by the category's key.
    Ships { category: String },
    /// No empire with this kind of ship can have it.
    OtherShips { category: String },
    /// Only an empire these founded can have it.
    FoundedBy { founders: Founders },
    /// No empire these founded can have it.
    NotFoundedBy { founders: Founders },
    /// The empire owns too many planets for it, or too few.
    Planets,
    /// Only another kind of country can have it.
    OtherCountries,
    /// Something has to happen in the game first.
    NotYet,
    /// Something that happened in the game rules it out.
    TooLate,
    /// Anything else, as the files write it.
    Condition { key: String },
}

impl ResearchView {
    pub fn without_game_data(held: EmpireTechnologies) -> Self {
        Self {
            held,
            standings: Vec::new(),
            tiers: Vec::new(),
        }
    }
}

impl GameData {
    /// Every technology, in definition order.
    pub fn technology_views(&self) -> Vec<TechnologyView> {
        let unlocks = (self.empires.technology_unlocks)
            .get_or_init(|| technology_unlocks::load(&self.layout));
        let givers = (self.empires.technology_givers)
            .get_or_init(|| technology_givers::load(&self.layout, &self.scripts, &self.variables));
        let view = |def: &TechnologyDef| {
            let name = self.loc.name_or_readable(&def.key);
            let (repeatable, most) = match def.repeats {
                None => (false, None),
                Some(Repeats::Forever) => (true, None),
                Some(Repeats::UpTo(most)) => (true, Some(most)),
            };
            let suffixed = OTHER_NAMES.iter().map(|end| format!("{}{end}", def.key));
            let mut other_names = Vec::new();
            for key in def
                .swaps
                .iter()
                .map(|swap| swap.name.clone())
                .chain(suffixed)
            {
                let other = self.loc.name(&key).filter(|other| *other != name);
                other_names.extend(other.filter(|other| !other_names.contains(other)));
            }
            let (given_by, more_givers) = self.giver_views(def, givers);
            TechnologyView {
                other_names,
                description: self.loc.description(&format!("{}_desc", def.key)),
                icon: self.technology_icon(def),
                area: def.area,
                category: self.category_name(def.category.as_deref()),
                category_icon: self.category_icon(def.category.as_deref()),
                tier: def.tier,
                cost: def.cost,
                repeatable,
                most,
                rare: def.rare,
                dangerous: def.dangerous,
                requires: def.requires.clone(),
                unlocks: self.unlock_views(def, unlocks.get(&def.key).map_or(&[], Vec::as_slice)),
                effects: self.effect_views(def),
                givers: given_by,
                more_givers,
                source: self.layout.mod_of(&def.source),
                key: def.key.clone(),
                name,
            }
        };
        self.empires.technologies.iter().map(view).collect()
    }

    fn category_name(&self, key: Option<&str>) -> String {
        key.map(|key| self.loc.name_or_readable(key))
            .unwrap_or_default()
    }

    fn category_icon(&self, key: Option<&str>) -> Option<String> {
        let category = self.empires.technology_categories.get(key?)?;
        self.icon_key(category.icon.as_deref()?)
    }

    fn shown_as(&self, def: &TechnologyDef, swap: &TechnologySwap) -> ShownAs {
        let category = swap.category.as_deref().or(def.category.as_deref());
        let own = || self.icon_key(&format!("{ICONS}/{}.dds", swap.name));
        ShownAs {
            name: (self.loc.name(&swap.name))
                .unwrap_or_else(|| self.loc.name_or_readable(&def.key)),
            description: (self.loc.description(&format!("{}_desc", swap.name)))
                .or_else(|| self.loc.description(&format!("{}_desc", def.key))),
            icon: (swap.own_icon.then(own).flatten()).or_else(|| self.technology_icon(def)),
            area: swap.area.unwrap_or(def.area),
            category: self.category_name(category),
            category_icon: self.category_icon(category),
        }
    }

    fn technology_icon(&self, def: &TechnologyDef) -> Option<String> {
        let own = |name: &str| self.icon_key(&format!("{ICONS}/{name}.dds"));
        match def.icon.as_deref() {
            Some(icon) => self.icon_key(icon).or_else(|| own(icon)),
            None => None,
        }
        .or_else(|| own(&def.key))
        .or_else(|| self.sprite_key(&format!("GFX_{}", def.key)))
    }

    /// What save country `id` of `session` has researched and how every technology stands for it;
    /// `None` for a country that researches nothing.
    pub fn research_view(
        &self,
        session: &Session,
        id: u32,
    ) -> Result<Option<ResearchView>, EntityError> {
        let doc = session.doc();
        let Some(held) = entity::get_technologies(doc, id)? else {
            return Ok(None);
        };
        let government = entity::get_government(doc, id)?;
        let past = entity::get_empire_past(doc, id)?;
        let save = SaveFacts::read(session);
        let graph = session.graph();
        let researcher = Researcher::new(
            self,
            government.as_ref(),
            &past,
            &held,
            &save,
            graph.global_flags.iter().map(|flag| flag.name.as_str()),
            !graph.player_countries.contains(&id),
            Circumstances::read(session, id),
        );
        let (standings, tiers) = self.standings(&researcher, &held);
        Ok(Some(ResearchView {
            held,
            standings,
            tiers,
        }))
    }

    fn standings(
        &self,
        empire: &Researcher<'_>,
        research: &EmpireTechnologies,
    ) -> (Vec<TechnologyStanding>, Vec<TierView>) {
        let defs = &self.empires.technologies;
        let holds = |key: &str| empire.holds(key);
        let web = Web::new(defs);
        let potentials: Vec<Option<bool>> = (defs.iter())
            .map(|def| def.potential.evaluate(empire))
            .collect();
        let needs = web.needs(&holds, &|at| potentials[at] == Some(false));
        let starting: Vec<bool> = defs.iter().map(|def| empire.starts_with(def)).collect();
        let shown: Vec<Option<ShownAs>> = (defs.iter())
            .map(|def| Some(self.shown_as(def, empire.swap(def)?)))
            .collect();
        let areas: Vec<ResearchArea> = (defs.iter().zip(&shown))
            .map(|(def, shown)| shown.as_ref().map_or(def.area, |shown| shown.area))
            .collect();
        let mut tiers: HashMap<(ResearchArea, u32), TierView> = HashMap::new();
        for (def, &area) in defs.iter().zip(&areas) {
            tiers.entry((area, def.tier)).or_insert_with(|| {
                let opens = self.empires.technology_tiers.get(&def.tier.to_string());
                let below = def.tier.checked_sub(1);
                TierView {
                    area,
                    tier: def.tier,
                    needs: opens.map_or(0, |tier| tier.needs),
                    has: below.map_or(0, |tier| researched(defs, &areas, (area, tier), &holds)),
                }
            });
        }
        let places = |at: Vec<usize>| at.into_iter().map(|place| place as u32).collect::<Vec<_>>();
        let mut standings = (defs.iter().zip(needs).zip(shown).enumerate())
            .map(|(at, ((def, needs), shown_as))| {
                let has = holds(&def.key);
                let potential = potentials[at];
                let mut unread = Default::default();
                if potential.is_none() {
                    def.potential.unknown_keys(empire, &mut unread);
                }
                let tier = &tiers[&(areas[at], def.tier)];
                let met = (def.requires.iter()).all(|group| group.iter().any(|key| holds(key)));
                let listed = |area: &sgf_core::views::technologies::AreaResearch| {
                    area.options.contains(&def.key)
                };
                let status = if (research.areas.iter()).any(|area| {
                    area.current
                        .as_ref()
                        .is_some_and(|c| c.technology == def.key)
                }) {
                    TechnologyStatus::Researching
                } else if finished(def, empire.level(&def.key)) {
                    TechnologyStatus::Researched
                } else if research.kept_on_offer.contains(&def.key) {
                    TechnologyStatus::KeptOnOffer
                } else if research.areas.iter().any(listed) {
                    TechnologyStatus::OnOffer
                } else if def.weight.is_none() && def.from_debris {
                    TechnologyStatus::FromEventsOrDebris
                } else if def.weight.is_none() {
                    TechnologyStatus::FromEvents
                } else if !web.complete(def, &holds) {
                    TechnologyStatus::NeedsMod
                } else if potential == Some(false) {
                    TechnologyStatus::CantBeOffered
                } else if !met {
                    TechnologyStatus::NeedsOthers
                } else if tier.has < tier.needs {
                    TechnologyStatus::TierLocked
                } else if potential.is_none() {
                    TechnologyStatus::MayBeOffered
                } else if (def.weight.as_ref()).is_some_and(|weight| weight.range(empire).1 <= 0.0)
                {
                    TechnologyStatus::NoChance
                } else {
                    TechnologyStatus::CanBeOffered
                };
                TechnologyStanding {
                    shown_as,
                    starting: starting[at],
                    status,
                    barred: self.bars(empire.barred(&def.potential)),
                    unread: unread.into_iter().collect(),
                    needs: places(needs),
                    dependents: match has {
                        true => places(web.dependents(at, &holds, &|at| starting[at])),
                        false => Vec::new(),
                    },
                    chance: None,
                }
            })
            .collect::<Vec<_>>();
        self.estimate_chances(empire, research, &areas, &mut standings);
        let mut tiers: Vec<TierView> = tiers.into_values().collect();
        tiers.sort_by_key(|tier| (tier.area.key(), tier.tier));
        (standings, tiers)
    }

    fn bars(&self, barred: Vec<Barred>) -> Vec<TechnologyBar> {
        let name = |key: &String| {
            self.loc.name(key).unwrap_or_else(|| {
                // An ethic or a perk without a name of its own reads better without its kind.
                Localisation::readable(key.split_once('_').map_or(key.as_str(), |(_, rest)| rest))
            })
        };
        let mut told: Vec<TechnologyBar> = Vec::new();
        for reason in barred {
            let bar = match reason {
                Barred::Lacks(keys) => {
                    let mut names: Vec<String> = Vec::new();
                    for key in &keys {
                        let name = name(key);
                        if !names.contains(&name) {
                            names.push(name);
                        }
                    }
                    TechnologyBar::Needs { names }
                }
                Barred::Has(key) => TechnologyBar::Excludes { name: name(&key) },
                Barred::Dlc(dlc) => TechnologyBar::Needs { names: vec![dlc] },
                Barred::WithoutDlc(dlc) => TechnologyBar::Excludes { name: dlc },
                Barred::Nomadic(true) => TechnologyBar::NomadsOnly,
                Barred::Nomadic(false) => TechnologyBar::NoNomads,
                Barred::Ships(category, true) => TechnologyBar::Ships { category },
                Barred::Ships(category, false) => TechnologyBar::OtherShips { category },
                Barred::FoundedBy(founders, true) => TechnologyBar::FoundedBy { founders },
                Barred::FoundedBy(founders, false) => TechnologyBar::NotFoundedBy { founders },
                Barred::Planets => TechnologyBar::Planets,
                Barred::OtherCountry => TechnologyBar::OtherCountries,
                Barred::Event(true) => TechnologyBar::NotYet,
                Barred::Event(false) => TechnologyBar::TooLate,
                Barred::Other(key) => TechnologyBar::Condition { key },
            };
            if !told.contains(&bar) {
                told.push(bar);
            }
        }
        told
    }
}
