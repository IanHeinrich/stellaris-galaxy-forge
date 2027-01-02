//! A named leader the scripts make, and what hiring them out does, as read from the scripts.

use std::path::PathBuf;

use sgf_core::cst::Node;
use sgf_core::ops::ScriptVariable;
use sgf_core::views::leader_roster::PendingEvent;

use crate::empires::precursor_intros::named_by_scope;
use crate::install::script::whole;
use crate::install::walk::{Script, once};
use crate::registries::species_classes::LeaderAges;
use crate::scripts::said::SaidEffect;

/// The variables of an empire that count the leaders it hired: one spaces the offers, and the
/// other is what the memory vaults multiply.
pub const COUNTERS: [&str; 2] = ["paragon_chance_negative", "paragon_memory_vault"];

/// The portrait of a species a script makes.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) enum Portrait {
    /// One the game rolls among those of its class.
    #[default]
    Rolled,
    Fixed(String),
    /// Taken from elsewhere as the script runs.
    Elsewhere,
}

impl Portrait {
    pub(super) fn read(value: Option<String>) -> Self {
        match value {
            Some(name) if named_by_scope(&name) => Self::Elsewhere,
            value => fixed(value).map_or(Self::Rolled, Self::Fixed),
        }
    }

    pub(super) fn fixed(&self) -> Option<&str> {
        match self {
            Self::Fixed(name) => Some(name),
            Self::Rolled | Self::Elsewhere => None,
        }
    }
}

/// A species a script makes.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Species {
    pub class: Option<String>,
    pub portrait: Portrait,
    pub name_list: Option<String>,
    pub traits: Vec<String>,
    pub(super) immortal: bool,
    /// The [`At::branch`] it is made in.
    pub(super) branch: usize,
    /// The case that branch is, where a roll alone decides that it is taken.
    pub case: Option<Case>,
}

/// A case of a random list that nothing but the roll and `barred` decides on.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Case {
    /// The branch of the list.
    pub list: usize,
    /// The classes of the empire's own species that rule it out.
    pub barred: Vec<String>,
}

impl Species {
    /// Whether `other` is this same species but for its class, and for where it is made.
    pub fn differs_in_class(&self, other: &Self) -> bool {
        self.any_class() == other.any_class()
    }

    fn any_class(&self) -> Self {
        Self {
            class: None,
            ..self.unplaced()
        }
    }

    fn unplaced(&self) -> Self {
        Self {
            branch: 0,
            case: None,
            ..self.clone()
        }
    }
}

/// A leader a script makes, with what it sets on them afterwards.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Made {
    /// `None` for a name rolled or taken from elsewhere.
    pub name: Option<String>,
    pub class: Option<String>,
    pub tier: Option<String>,
    /// The species they may be of: none when it is not made for them, several when which one
    /// depends on the game.
    pub species: Vec<Species>,
    /// The global event target that names their species, where some script makes it for that
    /// target and none of those followed does: `species` then has it as made there.
    pub species_target: Option<String>,
    pub level: u32,
    pub gender: Option<String>,
    /// `None` too when which one depends on the game.
    pub ethic: Option<String>,
    pub description: Option<String>,
    pub catch_phrase: Option<String>,
    pub immortal: bool,
    pub event_leader: bool,
    pub hide_age: bool,
    /// `None` when the script leaves it to the game.
    pub ages: Option<LeaderAges>,
    pub traits: Vec<String>,
    /// The game rolls more traits beside those.
    pub rolled: bool,
    pub flags: Vec<String>,
    /// Those of `flags` the hire sets.
    pub(super) hired_flags: Vec<String>,
    /// The global event target that names them.
    pub target: Option<String>,
    /// The one that names whom they are a copy of, where a script looks for it before it offers
    /// them.
    pub template_target: Option<String>,
    /// The [`At::branch`] they are made in.
    pub(super) branch: usize,
    /// Something about them is rolled, or depends on a condition.
    pub unsure: bool,
    /// They are made in the empire itself, where a ship or an army was put away.
    pub(super) in_turn: bool,
    /// What is set on them that nothing here reads.
    pub left_out: Vec<SaidEffect>,
    /// A variable is set on them.
    pub(super) variables: bool,
}

impl Made {
    /// `None` for a level the script does not say outright.
    pub(super) fn set_level(&mut self, level: Option<f64>) {
        match level {
            Some(level) => self.level = whole(level).max(1),
            None => self.unsure = true,
        }
    }

    /// Whether `other` is this same leader, whatever branches the two are made in and whatever
    /// nothing here reads.
    pub(super) fn alike(&self, other: &Self) -> bool {
        self.compared_by(Species::unplaced) == other.compared_by(Species::unplaced)
    }

    /// [`Self::alike`], but for the class of their species.
    pub(super) fn alike_in_any_class(&self, other: &Self) -> bool {
        self.compared_by(Species::any_class) == other.compared_by(Species::any_class)
    }

    fn compared_by(&self, species: impl Fn(&Species) -> Species) -> Self {
        Self {
            branch: 0,
            left_out: Vec::new(),
            species: self.species.iter().map(species).collect(),
            ..self.clone()
        }
    }

    /// The portrait of every species they may be of, `None` when the script fixes no one.
    pub fn portrait(&self) -> Option<&str> {
        let first = &self.species.first()?.portrait;
        let same = self.species.iter().all(|each| each.portrait == *first);
        first.fixed().filter(|_| same)
    }
}

/// An event a hire fires.
#[derive(Debug, Clone)]
pub(super) struct Fired {
    pub(super) id: String,
    /// The leader it is fired for.
    pub(super) leader: Option<usize>,
    /// It fires some time after.
    pub(super) later: bool,
}

/// What the option that hires a leader does, and the events that make and offer them do before it.
#[derive(Debug, Clone, Default)]
pub(crate) struct Hire {
    pub(super) leader: Option<usize>,
    /// The event targets it takes a leader from that nothing followed so far has made.
    pub(super) wanted: Vec<String>,
    /// It gives a ship, or puts the leader aboard one.
    pub ship: bool,
    /// It fires an event, but for one that only sets flags at once, or starts a chain, a
    /// situation or a project.
    pub story: bool,
    pub(super) fired: Vec<Fired>,
    /// The events it always fires for the empire some days later.
    pub waiting: Vec<PendingEvent>,
    /// It leaves something to count by that `variables` and `deposits` have no place for.
    pub state: bool,
    /// What it does to the variables of the empire, the window that offers the leader included.
    pub variables: Variables,
    /// The types of deposit it always adds to the capital.
    pub deposits: Vec<String>,
    /// The global flags to write, which keep the leader from being offered again.
    pub global_flags: Vec<String>,
    /// The global flags it sets, and whether that, or taking one back, depends on a condition.
    pub(super) set: Vec<(String, bool)>,
    /// Those it always takes back after setting them.
    pub(super) undone: Vec<String>,
    /// The global flags it takes back that it did not set, and whether only on a condition.
    pub(super) cleared: Vec<(String, bool)>,
    /// The flags it sets on the empire, and whether only on a condition.
    pub country_flags: Vec<(String, bool)>,
    /// What else it does, each once.
    pub left_out: Vec<SaidEffect>,
}

/// What a script does to the variables of an empire.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Variables {
    /// Those it always sets, each to a number it says outright.
    pub set: Vec<ScriptVariable>,
    /// It changes one in some other way, which depends on the game.
    pub(super) changed: bool,
}

impl Hire {
    /// This, with each global flag it sets only on a condition said instead.
    pub(super) fn always(mut self) -> Self {
        for (flag, conditional) in std::mem::take(&mut self.set) {
            if conditional {
                let left = SaidEffect::new("set_global_flag", Some(&flag), true);
                once(&mut self.left_out, left);
            } else {
                self.set.push((flag, false));
            }
        }
        self
    }
}

impl Variables {
    /// Note what effect `key`, one that changes a variable, does as `node`, which only some games
    /// run when it is `conditional`.
    pub(super) fn read(&mut self, script: &Script<'_>, key: &str, node: &Node, conditional: bool) {
        let which = || script.field(node, "which");
        if is_one_of(
            &COUNTERS,
            which().or_else(|| script.field(node, "variable")),
        ) {
            return;
        }
        let name = which().filter(|name| key == "set_variable" && !named_by_scope(name));
        match (name, script.number(node, "value")) {
            (Some(name), Some(value)) if !conditional => {
                self.set.retain(|held| held.name != name);
                self.set.push(ScriptVariable { name, value });
            }
            _ => self.changed = true,
        }
    }
}

/// A leader a window offers for hire, or one who takes turns with a ship or an army.
#[derive(Debug, Clone)]
pub(crate) struct Offered {
    pub made: Made,
    pub hire: Hire,
    /// They take turns with a ship or an army, which is put away as they are made.
    pub takes_turns: bool,
    /// The file of the script that offers them.
    pub file: PathBuf,
}

/// The effect of [`Hire::left_out`] that sets `flag` on the empire.
pub(super) fn sets_country_flag(flag: &str) -> SaidEffect {
    SaidEffect::new("set_country_flag", Some(flag), false)
}

/// Whether `left` of [`Hire::left_out`] is a flag of the empire or the galaxy.
pub(super) fn is_story_flag(left: &SaidEffect) -> bool {
    left.key.ends_with("_country_flag") || left.key.ends_with("_global_flag")
}

/// A key or a name the script gives outright, `None` for one rolled or worked out as it runs.
pub(super) fn fixed(value: Option<String>) -> Option<String> {
    value.filter(|text| {
        !text.is_empty()
            && text != "random"
            && !text.starts_with("random_")
            && !named_by_scope(text)
    })
}

pub(super) fn is_one_of(known: &[&str], name: Option<String>) -> bool {
    name.is_some_and(|name| known.contains(&name.as_str()))
}
