//! The species and the portrait of a paragon whose script leaves them to the game: a species it
//! rolls, or one a fallen empire has. The same paragon rolls the same look each time.

use sgf_core::entity::get_target_species;
use sgf_core::rng::{GOLDEN, mix};
use sgf_core::session::Session;
use sgf_core::views::leader_roster::{NewSpecies, ParagonSpecies};

use super::ParagonRefusal;
use super::made::{Made, Portrait, Species};
use crate::GameData;
use crate::empires::leader_faces::BOTH_GENDERS;
use crate::registries::portrait_sets;
use crate::rng::Rng;

/// The classes the game rolls that leave out machines, for which any normal one does.
const ROLLED_CLASSES: [&str; 2] = ["random_non_machine", "random"];
const NORMAL: &str = "BIOLOGICAL";

/// The genders of a leader of a species that has both.
const GENDERS: [&str; 2] = ["female", "male"];

/// What settles the species and the portrait of a paragon.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) enum Looks {
    /// Their script, the same in every game.
    #[default]
    Script,
    /// A roll of one of these.
    Rolled(Vec<Candidate>),
    /// The species the global event target `target` names, or a roll of one like `made`, which the
    /// scripts make for it, in a save without it.
    Target { target: String, made: Species },
}

/// A species a roll alone can make of a paragon, which differs from the others in its class.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Candidate {
    species: Species,
    /// The classes of the empire's own species that rule it out.
    barred: Vec<String>,
}

/// What a paragon looks like in one save.
pub(super) struct Look {
    pub species: ParagonSpecies,
    pub portrait: String,
    pub gender: Option<String>,
}

/// The stream that settles what the script of paragon `name` leaves to the game.
pub(super) fn rolls(name: &str) -> Rng {
    Rng::new((name.bytes()).fold(GOLDEN, |seed, b| mix(seed ^ u64::from(b))))
}

impl Looks {
    pub(super) fn of(made: &Made) -> Result<Self, ParagonRefusal> {
        let first = made.species.first().ok_or(ParagonRefusal::Unreadable)?;
        let elsewhere = |species: &Species| species.portrait == Portrait::Elsewhere;
        if made.species.iter().any(elsewhere) {
            return Err(ParagonRefusal::LooksVary);
        }
        if let Some(target) = &made.species_target {
            return Ok(Self::Target {
                target: target.clone(),
                made: first.clone(),
            });
        }
        let same = |species: &Species| {
            (&species.class, &species.portrait) == (&first.class, &first.portrait)
        };
        if made.species.iter().all(same) && first.portrait != Portrait::Rolled {
            return Ok(Self::Script);
        }
        if !made.species.iter().all(|each| each.differs_in_class(first)) {
            return Err(ParagonRefusal::LooksVary);
        }
        if made.species.iter().all(same) {
            return Ok(Self::Rolled(vec![Candidate {
                species: first.clone(),
                barred: Vec::new(),
            }]));
        }
        let list = first.case.as_ref().map(|case| case.list);
        let candidates = made.species.iter().map(|species| {
            let case = (species.case.as_ref()).filter(|case| Some(case.list) == list)?;
            Some(Candidate {
                species: species.clone(),
                barred: case.barred.clone(),
            })
        });
        let candidates: Option<Vec<Candidate>> = candidates.collect();
        (candidates.map(Self::Rolled)).ok_or(ParagonRefusal::LooksVary)
    }
}

impl GameData {
    /// The species made for a paragon of `species` whose look `looks` settles, and their portrait,
    /// with no save to go by.
    pub(super) fn new_look(
        &self,
        looks: &Looks,
        species: &Species,
        gender: Option<&str>,
        rng: &mut Rng,
    ) -> Result<(NewSpecies, String), ParagonRefusal> {
        let candidates = match looks {
            Looks::Script => {
                let Portrait::Fixed(portrait) = &species.portrait else {
                    return Err(ParagonRefusal::LooksVary);
                };
                let class = self.classes_of(species);
                let class = rng.pick(&class).ok_or(ParagonRefusal::Unreadable)?;
                return Ok((made_of(species, class), portrait.clone()));
            }
            Looks::Rolled(candidates) => candidates.iter().map(|each| &each.species).collect(),
            Looks::Target { made, .. } => vec![made],
        };
        if candidates
            .iter()
            .any(|each| self.classes_of(each).is_empty())
        {
            return Err(ParagonRefusal::Unreadable);
        }
        self.roll(&candidates, gender, rng)
            .ok_or(ParagonRefusal::LooksVary)
    }

    /// The look `looks` gives paragon `name`, whose script gives them gender `gender`, in an empire
    /// of the save whose own species is of class `own`; `None` for the one their offer has.
    pub(super) fn look_in(
        &self,
        name: &str,
        looks: &Looks,
        session: &Session,
        own: Option<&str>,
        gender: Option<&str>,
    ) -> Option<Look> {
        let mut rng = rolls(name);
        match looks {
            Looks::Script => None,
            Looks::Rolled(candidates) => {
                let open =
                    |each: &&Candidate| !each.barred.iter().any(|class| Some(&**class) == own);
                let open: Vec<&Species> = (candidates.iter().filter(open))
                    .map(|each| &each.species)
                    .collect();
                let (species, portrait) = self.roll(&open, gender, &mut rng)?;
                Some(Look {
                    species: ParagonSpecies::New(species),
                    portrait,
                    gender: gender.map(str::to_owned),
                })
            }
            Looks::Target { target, .. } => {
                let held = get_target_species(session.doc(), target)?;
                let portrait = Some(held.portrait).filter(|name| !name.is_empty())?;
                let theirs = held
                    .gender
                    .as_deref()
                    .filter(|theirs| *theirs != BOTH_GENDERS);
                let gender = (gender.or(theirs)).or_else(|| rng.pick(&GENDERS).copied())?;
                let portrait = self
                    .drawn_portrait(&portrait, held.class.as_deref(), Some(gender), &mut rng)
                    .unwrap_or(portrait);
                Some(Look {
                    species: ParagonSpecies::Held { species: held.id },
                    portrait,
                    gender: Some(gender.to_owned()),
                })
            }
        }
    }

    /// One of `candidates` of a class whose portraits the install has, and one of those.
    fn roll(
        &self,
        candidates: &[&Species],
        gender: Option<&str>,
        rng: &mut Rng,
    ) -> Option<(NewSpecies, String)> {
        let portraits = |class: &str| -> Vec<&str> {
            let mut names = portrait_sets::of_class(&self.empires.portrait_sets, class);
            names.retain(|name| {
                self.drawn_portrait(name, Some(class), gender, &mut rolls(name))
                    .is_some()
            });
            names
        };
        let looks: Vec<(&Species, Vec<&str>)> = (candidates.iter())
            .map(|&species| {
                let mut classes = self.classes_of(species);
                if species.portrait == Portrait::Rolled {
                    classes.retain(|class| !portraits(class).is_empty());
                }
                (species, classes)
            })
            .filter(|(_, classes)| !classes.is_empty())
            .collect();
        let (species, classes) = rng.pick(&looks)?;
        let class = rng.pick(classes)?;
        let portrait = match &species.portrait {
            Portrait::Fixed(portrait) => portrait.clone(),
            Portrait::Rolled => {
                let name = *rng.pick(&portraits(class))?;
                self.drawn_portrait(name, Some(class), gender, rng)?
            }
            Portrait::Elsewhere => return None,
        };
        Some((made_of(species, class), portrait))
    }

    /// The class of `species`, or for one the game rolls the normal classes any game can roll.
    fn classes_of<'a>(&'a self, species: &'a Species) -> Vec<&'a str> {
        let Some(class) = species.class.as_deref() else {
            return Vec::new();
        };
        if !class.starts_with("random") {
            return vec![class];
        }
        if !ROLLED_CLASSES.contains(&class) {
            return Vec::new();
        }
        self.empires
            .species_classes
            .entries()
            .filter(|(_, def)| {
                def.randomized && def.gendered && def.archetype.as_deref() == Some(NORMAL)
            })
            .map(|(key, _)| key)
            .collect()
    }
}

fn made_of(species: &Species, class: &str) -> NewSpecies {
    NewSpecies {
        class: class.to_owned(),
        name_list: species.name_list.clone(),
        traits: species.traits.clone(),
    }
}
