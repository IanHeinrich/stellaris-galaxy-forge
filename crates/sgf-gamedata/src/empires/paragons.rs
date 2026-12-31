//! The paragons an install and its mods define, for one to be added to an empire: the leaders
//! with a name of their own whom an event offers for hire, read from the scripts that make them.
//!
//! One is a leader some option tagged `hire_leader` takes on, made at a tier above the first
//! with a fixed name and a biography. That leaves out the roles a rolled leader fills and the
//! leaders of enemies, neither of whom such an option offers. A leader who takes turns with a
//! ship or an army has no such option and is listed too, and one of them, Gray, the game can be
//! left to make. Who can be added is judged by what the hiring does besides, and an effect
//! nothing here knows is said beside the leader rather than kept from the player.

mod choices;
mod find;
mod gate;
mod looks;
mod made;
mod read;

use std::collections::HashSet;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use sgf_core::entity::{GRAY, event_story, trait_story};
use sgf_core::ops::NewParagon;
use sgf_core::projections::name::NameTemplate;
use sgf_core::views::leader_roster::{ParagonHints, ParagonSpecies, ParagonStory};
use ts_rs::TS;

use crate::GameData;
use crate::install::walk::once;
use crate::scripts::said::SaidEffect;
use looks::{Looks, rolls};
use made::{Hire, Offered};

pub use choices::{ParagonChoice, ParagonState};
pub(crate) use find::HIRE;
pub use made::COUNTERS;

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
    /// What settles their species and portrait, which `offer` gives as they are without a save.
    #[serde(skip)]
    #[ts(skip)]
    pub(crate) looks: Looks,
}

/// Whether a paragon can be added.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ParagonOffer {
    Add {
        paragon: Box<NewParagon>,
        /// What hiring them starts: an event, a chain of them, a situation or a project.
        story: ParagonStory,
        /// They lose heart or leave when the empire's ethics change.
        minds_ethics: bool,
        /// What hiring them does in the game that adding them does not, said as the script says
        /// it, each once. Resources given once and the counts that space the offers go unsaid.
        left_out: Vec<String>,
        /// Something in `left_out` is more than a flag the story keeps on the empire or the
        /// galaxy.
        does_more: bool,
        /// The game gives them traits it rolls, beside those they are added with.
        rolls_traits: bool,
    },
    /// Gray, whom the game makes itself from the event
    /// [`Op::AddGray`](sgf_core::ops::Op::AddGray) leaves waiting on an empire.
    Gray,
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
    /// Hiring them changes a variable, or adds a deposit somewhere other than the capital, for
    /// their traits or stories to read.
    State,
    /// Their species or portrait depends on more of the game than an add can tell.
    LooksVary,
    /// The scripts do not say all of who they are, such as traits that are all rolled or a
    /// species that is not their own.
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
    looks: Looks,
}

impl GameData {
    /// Every paragon the install and its mods define, in the order of the files that offer them.
    /// The first call follows the scripts and the rest share what it read.
    pub fn paragon_views(&self) -> Vec<ParagonView> {
        let text = |key: &String| self.loc.description(key);
        self.leaders
            .paragons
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
                        looks: version.looks.clone(),
                    })
                    .collect(),
                source: self.layout.mod_of(&paragon.file),
            })
            .collect()
    }

    /// Several events may offer the same person: those of one class are one version, the one an
    /// add leaves least out of.
    fn read_paragons(&self) -> Vec<Paragon> {
        let minding = find::flags_minding_ethics(self);
        let mut paragons: Vec<Paragon> = Vec::new();
        for offered in find::offered(self) {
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
                    let short = |offer: &ParagonOffer| match offer {
                        ParagonOffer::Add { story, .. } => {
                            u8::from(*story == ParagonStory::NotStarted)
                        }
                        ParagonOffer::Gray => 0,
                        ParagonOffer::Refused { .. } => 2,
                    };
                    if short(&version.offer) < short(&same.offer) {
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
        let class = made.class.clone()?;
        let tier = made.tier.clone()?;
        let above_first = self.leaders.leader_tiers.get(&tier)?.tier > 1;
        let description = made.description.clone().filter(|_| above_first)?;
        let looks = Looks::of(made);
        let offer = match self.new_paragon(name, offered, looks.clone()) {
            Ok(mut paragon) => {
                let hire = &offered.hire;
                let mut left_out = hire.left_out.clone();
                let story = self.start_story(&mut paragon, hire, &mut left_out);
                set_flags_beside_variables(&mut paragon, hire, &mut left_out);
                ParagonOffer::Add {
                    minds_ethics: paragon.flags.iter().any(|flag| minding.contains(flag)),
                    story,
                    does_more: (left_out.iter())
                        .any(|left| !hire.story || !made::is_story_flag(left)),
                    left_out: left_out.iter().map(SaidEffect::to_string).collect(),
                    rolls_traits: made.rolled,
                    paragon: Box::new(paragon),
                }
            }
            Err(ParagonRefusal::ChangesForm) if self.makes_gray(name) => ParagonOffer::Gray,
            Err(reason) => ParagonOffer::Refused { reason },
        };
        Some(Version {
            class: (self.leaders.leader_classes.current(&class))
                .map_or(class, |known| known.key.clone()),
            tier,
            portrait: made.portrait().map(str::to_owned),
            hints: ParagonHints {
                event_target: made.target.clone(),
                flags: made.flags.clone(),
                custom_description: Some(description.clone()),
            },
            description,
            catch_phrase: made.catch_phrase.clone(),
            offer,
            looks: looks.unwrap_or_default(),
        })
    }

    /// Have `paragon` start the story `hire` starts, where it is one of those
    /// [`event_story`] knows: with the event the hire leaves waiting and the flag it sets beside
    /// it, both as the script says them, and the flag out of `left_out`.
    fn start_story(
        &self,
        paragon: &mut NewParagon,
        hire: &Hire,
        left_out: &mut Vec<SaidEffect>,
    ) -> ParagonStory {
        if !hire.story {
            return ParagonStory::None;
        }
        let known = event_story(&paragon.flags).and_then(|story| {
            let event = hire.waiting.iter().find(|e| e.event == story.event)?;
            let mut flags = hire.country_flags.iter().map(|(flag, _)| flag);
            let flag = flags.find(|f| *f == story.country_flag)?;
            self.scripts.event(story.event)?;
            Some((story.story, event, flag))
        });
        let Some((story, event, flag)) = known else {
            return ParagonStory::NotStarted;
        };
        paragon.events.push(event.clone());
        once(&mut paragon.country_flags, flag.clone());
        let sets = made::sets_country_flag(flag);
        left_out.retain(|left| *left != sets);
        story
    }

    /// Whether `name` is Gray and the install has the event that makes them.
    fn makes_gray(&self, name: &str) -> bool {
        name == GRAY.name && self.scripts.event(GRAY.event).is_some()
    }

    fn new_paragon(
        &self,
        name: &str,
        offered: &Offered,
        looks: Result<Looks, ParagonRefusal>,
    ) -> Result<NewParagon, ParagonRefusal> {
        let Offered { made, hire, .. } = offered;
        if offered.takes_turns {
            return Err(ParagonRefusal::ChangesForm);
        }
        if hire.ship {
            return Err(ParagonRefusal::Ship);
        }
        if hire.state {
            return Err(ParagonRefusal::State);
        }
        let looks = looks?;
        let made_of = made.species.first().ok_or(ParagonRefusal::Unreadable)?;
        let class = made.class.as_ref().filter(|_| !made.unsure);
        let class = class
            .and_then(|class| self.leaders.leader_classes.current(class))
            .ok_or(ParagonRefusal::Unreadable)?;
        // One name draws the same look and age each time.
        let mut rng = rolls(name);
        let (species, portrait) =
            self.new_look(&looks, made_of, made.gender.as_deref(), &mut rng)?;
        let age = made
            .ages
            .unwrap_or_else(|| self.new_leader_ages(Some(&species.class), &species.traits))
            .draw(&mut rng);
        let story = trait_story(&made.traits).filter(|_| hire.story);
        let mut global_flags = hire.global_flags.clone();
        let mut country_flags = Vec::new();
        if let Some(story) = story {
            once(&mut global_flags, story.global_flag.to_owned());
            country_flags.extend(story.country_flags.map(str::to_owned));
        }
        Ok(NewParagon {
            class: class.key.clone(),
            tier: made.tier.clone().ok_or(ParagonRefusal::Unreadable)?,
            portrait,
            name: NameTemplate::plain(name),
            age,
            level: made.level,
            gender: made.gender.clone(),
            traits: made.traits.clone(),
            ethic: made.ethic.clone(),
            species: ParagonSpecies::New(species),
            custom_description: made.description.clone(),
            custom_catch_phrase: made.catch_phrase.clone(),
            immortal: made.immortal,
            event_leader: made.event_leader,
            hide_age: made.hide_age,
            flags: made.flags.clone(),
            event_target: (made.target.clone()).or_else(|| made.template_target.clone()),
            global_flags,
            country_flags,
            variables: hire.variables.set.clone(),
            capital_deposits: hire.deposits.clone(),
            events: Vec::new(),
        })
    }
}

/// Have `paragon` set the flags the hire always sets on the empire, where it sets a variable
/// beside them: what counts by the variable looks for the flag. One a story goes by stays out.
fn set_flags_beside_variables(
    paragon: &mut NewParagon,
    hire: &Hire,
    left_out: &mut Vec<SaidEffect>,
) {
    if hire.story || hire.variables.set.is_empty() {
        return;
    }
    for (flag, conditional) in &hire.country_flags {
        if !conditional {
            once(&mut paragon.country_flags, flag.clone());
            let sets = made::sets_country_flag(flag);
            left_out.retain(|left| *left != sets);
        }
    }
}
