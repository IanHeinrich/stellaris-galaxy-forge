//! What a civic asks of an empire: the `potential` and `possible` lists of
//! `common/governments/99_README_GOVERNMENT.txt`, which are no triggers but lists of keys an
//! empire must or must not hold. Judged against what the save holds, a list holds, fails with
//! the reasons, or asks something the save does not answer.

use sgf_core::cst::Node;
use sgf_core::views::government::EmpireGovernment;

use crate::registries::civics::Civics;
use crate::registries::species_classes::SpeciesClasses;

/// What of an empire a requirement names the keys of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Holding {
    Ethics,
    Authority,
    Civics,
    Origin,
    CountryType,
    SpeciesClass,
    SpeciesArchetype,
    Traits,
    GraphicalCulture,
    PreferredPlanetClass,
}

impl Holding {
    fn parse(key: &str) -> Option<Self> {
        Some(match key {
            "ethics" => Self::Ethics,
            "authority" => Self::Authority,
            "civics" => Self::Civics,
            "origin" => Self::Origin,
            "country_type" => Self::CountryType,
            "species_class" => Self::SpeciesClass,
            "species_archetype" => Self::SpeciesArchetype,
            "traits" => Self::Traits,
            "graphical_culture" => Self::GraphicalCulture,
            "preferred_planet_class" => Self::PreferredPlanetClass,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Requirement {
    /// `value` and `OR`: at least one of `keys`.
    Holds(Keys),
    /// `NOT` and `NOR`: none of `keys`.
    Lacks(Keys),
    Nomadic(bool),
    Always(bool),
    /// An `OR` of whole lists: every requirement of one of them.
    OneOf(Vec<Vec<Requirement>>),
    /// Anything else, such as a `country_trigger`.
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keys {
    pub what: Holding,
    pub keys: Vec<String>,
    /// The localisation key of what the game says in place of the keys' names.
    pub text: Option<String>,
}

/// Why a requirement fails.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reason {
    /// The empire holds none of the keys.
    Needs(Keys),
    /// The empire holds the keys, which are the ones of the requirement's it does.
    Excludes(Keys),
    /// The empire is nomadic, or for `true` is not.
    Nomadic(bool),
    /// No empire can meet it.
    Never,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fit {
    Fits,
    Fails(Vec<Reason>),
    /// It asks something the save does not answer.
    Unknown,
}

/// What an empire holds of each [`Holding`]; `None` for what the save does not say.
pub struct Empire<'a> {
    government: &'a EmpireGovernment,
    archetype: Option<&'a str>,
}

impl<'a> Empire<'a> {
    pub fn new(government: &'a EmpireGovernment, classes: &'a SpeciesClasses) -> Self {
        let class = government.founder.as_ref().map(|founder| &founder.class);
        Self {
            government,
            archetype: class.and_then(|class| classes.get(class)?.archetype.as_deref()),
        }
    }

    pub(crate) fn nomadic(&self) -> bool {
        self.government.nomadic
    }

    /// Whether the trigger `key = value` holds for the empire, its key one that names an ethic,
    /// an authority, an origin or a civic; `None` for any other, or where the save or the
    /// install does not say. The game leaves a civic whose own requirements the empire does not
    /// meet inactive, which `has_valid_civic` asks for.
    pub(crate) fn meets(&self, civics: &Civics, key: &str, value: &str) -> Option<bool> {
        match key {
            "has_ethic" => self.holds(Holding::Ethics, value),
            "has_authority" => self.holds(Holding::Authority, value),
            "has_origin" => self.holds(Holding::Origin, value),
            "has_civic" => self.holds(Holding::Civics, value),
            "has_valid_civic" => {
                if !self.holds(Holding::Civics, value)? {
                    return Some(false);
                }
                match judge(&civics.get(value)?.requirements, self) {
                    Fit::Fits => Some(true),
                    Fit::Fails(_) => Some(false),
                    Fit::Unknown => None,
                }
            }
            _ => None,
        }
    }

    pub(crate) fn holds(&self, what: Holding, key: &str) -> Option<bool> {
        let government = self.government;
        let founder = government.founder.as_ref();
        let is = |held: &Option<String>| Some(held.as_deref() == Some(key));
        let lists = |held: &[String]| Some(held.iter().any(|each| each == key));
        match what {
            Holding::Ethics => lists(&government.ethics),
            Holding::Civics => lists(&government.civics),
            Holding::Authority => is(&government.authority),
            Holding::Origin => is(&government.origin),
            Holding::CountryType => Some(government.country_type == key),
            Holding::GraphicalCulture => Some(government.graphical_culture.as_deref()? == key),
            Holding::SpeciesClass => Some(founder?.class == key),
            Holding::SpeciesArchetype => Some(self.archetype? == key),
            Holding::Traits => lists(&founder?.traits),
            // The preference is a trait the game names after the class.
            Holding::PreferredPlanetClass => {
                let mut preferences = founder?
                    .traits
                    .iter()
                    .filter(|each| each.starts_with("trait_") && each.ends_with("_preference"));
                let wanted = format!("trait_{key}_preference");
                let first = preferences.next()?;
                Some(*first == wanted || preferences.any(|each| *each == wanted))
            }
        }
    }
}

impl Requirement {
    /// What `block`, a `potential` or a `possible`, asks, all of which must hold.
    pub fn all_of(block: &Node, src: &[u8]) -> Vec<Self> {
        block
            .children()
            .iter()
            .flat_map(|child| Self::parse(child, src))
            .collect()
    }

    fn parse(node: &Node, src: &[u8]) -> Vec<Self> {
        let Some(key) = node.key_str(src) else {
            return Vec::new();
        };
        let value = node.scalar_str(src);
        let is_block = node.scalar_span().is_none();
        match key {
            "is_nomadic" => vec![match value {
                Some("yes") => Self::Nomadic(true),
                Some("no") => Self::Nomadic(false),
                _ => Self::Unknown,
            }],
            "always" => vec![match value {
                Some("yes") => Self::Always(true),
                Some("no") => Self::Always(false),
                _ => Self::Unknown,
            }],
            key if is_presentation(key) => Vec::new(),
            "AND" if is_block => Self::all_of(node, src),
            "OR" if is_block => vec![Self::OneOf(
                node.children()
                    .iter()
                    .map(|child| Self::parse(child, src))
                    .filter(|alternative| !alternative.is_empty())
                    .collect(),
            )],
            _ => match Holding::parse(key) {
                Some(what) if is_block => Self::lists(what, node, src),
                _ => vec![Self::Unknown],
            },
        }
    }

    fn lists(what: Holding, node: &Node, src: &[u8]) -> Vec<Self> {
        let keys = |node: &Node| Keys {
            what,
            keys: node
                .find_all("value", src)
                .filter_map(|value| Some(value.scalar_str(src)?.to_owned()))
                .collect(),
            text: node
                .find("text", src)
                .and_then(|text| Some(text.scalar_str(src)?.to_owned())),
        };
        node.children()
            .iter()
            .filter_map(|child| {
                let read = match child.key_str(src)? {
                    "value" => Self::Holds(Keys {
                        what,
                        keys: vec![child.scalar_str(src)?.to_owned()],
                        text: None,
                    }),
                    "OR" => Self::Holds(keys(child)),
                    "NOT" | "NOR" => Self::Lacks(keys(child)),
                    key if is_presentation(key) => return None,
                    _ => Self::Unknown,
                };
                Some(read)
            })
            .collect()
    }

    /// Whether it asks for one of `wanted` and nothing in their place, but for a civic that
    /// stands for the same, as the sovereign of the galaxy's does for a megacorporation.
    pub(crate) fn asks_for(&self, what: Holding, wanted: &[&str]) -> bool {
        match self {
            Self::Holds(held) => {
                held.what == what
                    && !held.keys.is_empty()
                    && held.keys.iter().all(|key| wanted.contains(&key.as_str()))
            }
            Self::OneOf(lists) => lists
                .iter()
                .any(|list| list.iter().any(|each| each.asks_for(what, wanted))),
            _ => false,
        }
    }

    fn judge(&self, empire: &Empire<'_>) -> Fit {
        let known = |holds: bool, reason: Reason| match holds {
            true => Fit::Fits,
            false => Fit::Fails(vec![reason]),
        };
        match self {
            Self::Always(holds) => known(*holds, Reason::Never),
            Self::Nomadic(wanted) => known(
                empire.government.nomadic == *wanted,
                Reason::Nomadic(*wanted),
            ),
            Self::Unknown => Fit::Unknown,
            Self::Holds(wanted) => {
                let held: Vec<_> = wanted
                    .keys
                    .iter()
                    .map(|key| empire.holds(wanted.what, key))
                    .collect();
                match held.contains(&Some(true)) {
                    true => Fit::Fits,
                    false if held.contains(&None) => Fit::Unknown,
                    false => Fit::Fails(vec![Reason::Needs(wanted.clone())]),
                }
            }
            Self::Lacks(barred) => {
                let held: Vec<_> = barred
                    .keys
                    .iter()
                    .map(|key| (key, empire.holds(barred.what, key)))
                    .collect();
                let keys: Vec<String> = held
                    .iter()
                    .filter(|(_, held)| *held == Some(true))
                    .map(|(key, _)| (*key).clone())
                    .collect();
                match keys.is_empty() {
                    false => Fit::Fails(vec![Reason::Excludes(Keys {
                        keys,
                        ..barred.clone()
                    })]),
                    true if held.iter().any(|(_, held)| held.is_none()) => Fit::Unknown,
                    true => Fit::Fits,
                }
            }
            Self::OneOf(lists) => one_of(lists.iter().map(|list| judge(list, empire)).collect()),
        }
    }
}

/// Whether `empire` meets every one of `requirements`. A failure is one whatever else the save
/// leaves open.
pub fn judge(requirements: &[Requirement], empire: &Empire<'_>) -> Fit {
    let mut reasons = Vec::new();
    let mut unknown = false;
    for requirement in requirements {
        match requirement.judge(empire) {
            Fit::Fits => {}
            Fit::Unknown => unknown = true,
            Fit::Fails(more) => {
                for reason in more {
                    if !reasons.contains(&reason) {
                        reasons.push(reason);
                    }
                }
            }
        }
    }
    match (reasons.is_empty(), unknown) {
        (false, _) => Fit::Fails(reasons),
        (true, true) => Fit::Unknown,
        (true, false) => Fit::Fits,
    }
}

/// The best of `fits`, one per alternative. Where every one fails, the reasons of the one that
/// asks least.
fn one_of(fits: Vec<Fit>) -> Fit {
    if fits.is_empty() || fits.contains(&Fit::Fits) {
        return Fit::Fits;
    }
    if fits.contains(&Fit::Unknown) {
        return Fit::Unknown;
    }
    fits.into_iter()
        .min_by_key(|fit| match fit {
            Fit::Fails(reasons) => reasons.len(),
            _ => 0,
        })
        .unwrap_or(Fit::Unknown)
}

/// The keys that only shape the game's tooltip.
fn is_presentation(key: &str) -> bool {
    matches!(
        key,
        "text"
            | "show_if_met"
            | "show_at_empire_creation"
            | "show_if_trigger_false"
            | "show_trigger_if_true"
    )
}
