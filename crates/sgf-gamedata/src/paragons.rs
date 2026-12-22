//! The paragons an install and its mods define, for one to be added to an empire: the leaders
//! with a name of their own whom an event offers for hire, read from the scripts that make them.
//!
//! One is a leader some option tagged `hire_leader` takes on, made at a tier above the first
//! with a fixed name and a biography. That leaves out the roles a rolled leader fills and the
//! leaders of enemies, neither of whom such an option offers. A leader who takes turns with a
//! ship or an army has no such option and is listed too. Who can be added is judged by what the
//! hiring does besides, and an effect nothing here knows is said beside the leader rather than
//! kept from the player.

mod choices;
mod read;

use std::collections::HashSet;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use sgf_core::projections::name::NameTemplate;
use sgf_core::rng::{GOLDEN, mix};
use sgf_core::views::leader_roster::{NewParagon, ParagonHints, ParagonSpecies};
use ts_rs::TS;

use crate::GameData;
use crate::rng::Rng;
use read::Offered;

pub use choices::{ParagonChoice, ParagonState};
pub(crate) use read::HIRE;

/// The classes the game rolls that leave out machines, for which any normal one does.
const ROLLED_CLASSES: [&str; 2] = ["random_non_machine", "random"];
const NORMAL: &str = "BIOLOGICAL";

/// A named leader the scripts make once in a galaxy.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ParagonView {
    /// The key of their name, which no other paragon has.
    pub key: String,
    pub name: String,
    /// One for each leader class the scripts make them in, in the order met.
    pub versions: Vec<ParagonVersion>,
    /// The mod whose script offers them; `None` for the base game.
    pub source: Option<String>,
}

/// A paragon as one leader class.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ParagonVersion {
    pub class: String,
    pub tier: String,
    /// `None` when it is not the same in each game.
    pub portrait: Option<String>,
    /// Their biography.
    pub description: Option<String>,
    /// What they say.
    pub catch_phrase: Option<String>,
    /// What tells them from the other leaders of a save, as far as the script says it.
    pub hints: ParagonHints,
    pub offer: ParagonOffer,
}

/// Whether a paragon can be added.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ParagonOffer {
    Add {
        paragon: Box<NewParagon>,
        /// They lose heart or leave when the empire's ethics change.
        minds_ethics: bool,
        /// What hiring them does in the game that adding them does not, said as the script says
        /// it, each once. Resources given once and the counts that space the offers go unsaid.
        left_out: Vec<String>,
    },
    Refused {
        reason: ParagonRefusal,
    },
}

/// Why a paragon cannot be added.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "snake_case")]
pub enum ParagonRefusal {
    /// They are a leader, a ship and an army by turns.
    ChangesForm,
    /// They come with a ship.
    Ship,
    /// Hiring them starts a story: an event, a chain of them, a situation or a project.
    Story,
    /// Hiring them sets a variable or adds a deposit, for their traits or stories to read.
    State,
    /// Their species or portrait depends on the game.
    LooksVary,
    /// The scripts do not say all of who they are, such as a trait that is rolled or a species
    /// that is not their own.
    Unreadable,
}

/// A paragon with the keys of their texts.
#[derive(Debug, Clone)]
pub(crate) struct Paragon {
    name: String,
    versions: Vec<Version>,
    file: PathBuf,
}

#[derive(Debug, Clone)]
struct Version {
    class: String,
    tier: String,
    portrait: Option<String>,
    description: String,
    catch_phrase: Option<String>,
    hints: ParagonHints,
    offer: ParagonOffer,
}

impl GameData {
    /// Every paragon the install and its mods define, in the order of the files that offer them.
    /// The first call follows the scripts and the rest share what it read.
    pub fn paragon_views(&self) -> Vec<ParagonView> {
        let text = |key: &String| self.loc.description(key);
        self.paragons
            .get_or_init(|| self.read_paragons())
            .iter()
            .map(|paragon| ParagonView {
                key: paragon.name.clone(),
                name: self
                    .loc
                    .resolve_template(&NameTemplate::plain(&paragon.name)),
                versions: (paragon.versions.iter())
                    .map(|version| ParagonVersion {
                        class: version.class.clone(),
                        tier: version.tier.clone(),
                        portrait: version.portrait.clone(),
                        description: text(&version.description),
                        catch_phrase: version.catch_phrase.as_ref().and_then(text),
                        hints: version.hints.clone(),
                        offer: version.offer.clone(),
                    })
                    .collect(),
                source: self.layout.mod_of(&paragon.file),
            })
            .collect()
    }

    /// Several events may offer the same person: those of one class are one version, and one
    /// that can be added stands for one that cannot.
    fn read_paragons(&self) -> Vec<Paragon> {
        let minding = read::flags_minding_ethics(self);
        let mut paragons: Vec<Paragon> = Vec::new();
        for offered in read::offered(self) {
            let Some(name) = offered.made.name.clone() else {
                continue;
            };
            let Some(version) = self.paragon_version(&name, &offered, &minding) else {
                continue;
            };
            let Some(known) = paragons.iter_mut().find(|known| known.name == name) else {
                paragons.push(Paragon {
                    name,
                    versions: vec![version],
                    file: offered.file,
                });
                continue;
            };
            let same = (known.versions.iter_mut()).find(|same| same.class == version.class);
            match same {
                Some(same) => {
                    let adds = |offer: &ParagonOffer| matches!(offer, ParagonOffer::Add { .. });
                    if adds(&version.offer) && !adds(&same.offer) {
                        *same = version;
                    }
                }
                None => known.versions.push(version),
            }
        }
        paragons
    }

    /// `None` for a leader who is no paragon: one of the first tier, or without a biography.
    fn paragon_version(
        &self,
        name: &str,
        offered: &Offered,
        minding: &HashSet<String>,
    ) -> Option<Version> {
        let made = &offered.made;
        let tier = made.tier.clone()?;
        let above_first = self.leader_tiers.get(&tier)?.tier > 1;
        let description = made.description.clone().filter(|_| above_first)?;
        let portrait = match made.looks().as_slice() {
            [(_, portrait)] => portrait.map(str::to_owned),
            _ => None,
        };
        let offer = match self.new_paragon(name, offered) {
            Ok(paragon) => ParagonOffer::Add {
                minds_ethics: paragon.flags.iter().any(|flag| minding.contains(flag)),
                paragon: Box::new(paragon),
                left_out: offered.hire.left_out.clone(),
            },
            Err(reason) => ParagonOffer::Refused { reason },
        };
        Some(Version {
            class: made.class.clone()?,
            tier,
            portrait,
            hints: ParagonHints {
                event_target: made.target.clone(),
                flags: made.flags.clone(),
                custom_description: Some(description.clone()),
            },
            description,
            catch_phrase: made.catch_phrase.clone(),
            offer,
        })
    }

    fn new_paragon(&self, name: &str, offered: &Offered) -> Result<NewParagon, ParagonRefusal> {
        let Offered { made, hire, .. } = offered;
        if offered.takes_turns {
            return Err(ParagonRefusal::ChangesForm);
        }
        if hire.ship {
            return Err(ParagonRefusal::Ship);
        }
        if hire.story {
            return Err(ParagonRefusal::Story);
        }
        if hire.state {
            return Err(ParagonRefusal::State);
        }
        let species = made.species.first().ok_or(ParagonRefusal::Unreadable)?;
        let portrait = match made.looks().as_slice() {
            [(_, Some(portrait))] => (*portrait).to_owned(),
            _ => return Err(ParagonRefusal::LooksVary),
        };
        let class = made.class.clone().ok_or(ParagonRefusal::Unreadable)?;
        if made.unsure || self.leader_classes.get(&class).is_none() {
            return Err(ParagonRefusal::Unreadable);
        }
        // One name draws the same class and age each time.
        let mut rng = Rng::new((name.bytes()).fold(GOLDEN, |seed, b| mix(seed ^ u64::from(b))));
        let species = ParagonSpecies {
            class: self
                .settled_class(species.class.as_deref(), &mut rng)
                .ok_or(ParagonRefusal::Unreadable)?,
            name_list: species.name_list.clone(),
            traits: species.traits.clone(),
        };
        let age = made
            .ages
            .unwrap_or_else(|| self.new_leader_ages(Some(&species.class), &species.traits))
            .draw(&mut rng);
        Ok(NewParagon {
            class,
            tier: made.tier.clone().ok_or(ParagonRefusal::Unreadable)?,
            portrait,
            name: NameTemplate::plain(name),
            age,
            level: made.level,
            gender: made.gender.clone(),
            traits: made.traits.clone(),
            ethic: made.ethic.clone(),
            species,
            custom_description: made.description.clone(),
            custom_catch_phrase: made.catch_phrase.clone(),
            immortal: made.immortal,
            event_leader: made.event_leader,
            hide_age: made.hide_age,
            flags: made.flags.clone(),
            event_target: made.target.clone(),
            global_flags: hire.global_flags.clone(),
        })
    }

    /// `class`, or for one the game rolls a normal class any game can roll.
    fn settled_class(&self, class: Option<&str>, rng: &mut Rng) -> Option<String> {
        let class = class?;
        if !class.starts_with("random") {
            return Some(class.to_owned());
        }
        if !ROLLED_CLASSES.contains(&class) {
            return None;
        }
        let normal: Vec<&str> = self
            .species_classes
            .entries()
            .filter(|(_, def)| {
                def.randomized && def.gendered && def.archetype.as_deref() == Some(NORMAL)
            })
            .map(|(key, _)| key)
            .collect();
        rng.pick(&normal).map(|class| (*class).to_owned())
    }
}
