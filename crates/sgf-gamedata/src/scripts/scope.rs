//! The scope rules every walk over Paradox effect script obeys: which blocks
//! are branches of the scope they are written in and which open one of their
//! own, what `prev` names, which scopes stand for a country, and how a
//! scripted effect is called.

use sgf_core::cst::Node;

/// Scopes whose `limit = { has_country_flag = … }` identifies an empire.
pub(crate) const COUNTRY_SCOPES: [&str; 4] = [
    "random_country",
    "any_country",
    "every_country",
    "random_playable_country",
];

/// The keys that save the scope they run in under an event target's name.
pub(crate) const SAVES_TARGET: [&str; 2] = ["save_global_event_target_as", "save_event_target_as"];

pub(crate) fn is_country_scope(key: &str) -> bool {
    COUNTRY_SCOPES.contains(&key)
}

/// The flag a country scope's `limit = { has_country_flag = … }` identifies its empire by.
pub(crate) fn country_flag<'s>(node: &Node, src: &'s [u8]) -> Option<&'s str> {
    node.find("limit", src)?
        .find("has_country_flag", src)?
        .scalar_str(src)
}

/// What a flag word does: `has_planet_flag`'s verb.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FlagVerb {
    Set,
    /// `set_timed_*_flag`, whose block gives the flag and how long it lasts.
    SetTimed,
    Has,
    Remove,
}

/// The holders whose flags a save writes in a planet's `flags`. A carrier is the body a colony
/// is on.
pub(crate) const PLANET_HOLDERS: [&str; 2] = ["planet", "carrier"];

/// A `*_flag` key as what it does and the holder it names: `set_timed_star_flag` is
/// [`FlagVerb::SetTimed`] and `star`.
pub(crate) fn flag_word(key: &str) -> Option<(FlagVerb, &str)> {
    let rest = key.strip_suffix("_flag")?;
    [
        ("set_timed_", FlagVerb::SetTimed),
        ("set_", FlagVerb::Set),
        ("has_", FlagVerb::Has),
        ("remove_", FlagVerb::Remove),
    ]
    .into_iter()
    .find_map(|(prefix, verb)| Some((verb, rest.strip_prefix(prefix)?)))
}

/// What `key` does with a planet's flags, when it is a word for them.
pub(crate) fn planet_flag(key: &str) -> Option<FlagVerb> {
    let (verb, holder) = flag_word(key)?;
    PLANET_HOLDERS.contains(&holder).then_some(verb)
}

/// The flag a `*_flag` statement names: its value, or its block's `flag`.
pub(crate) fn flag_named<'s>(node: &Node, src: &'s [u8]) -> Option<&'s str> {
    node.scalar_str(src)
        .or_else(|| node.find("flag", src)?.scalar_str(src))
}

/// The keys that open an event and fire one. A mod may still write the pops' of before 4.0.
const EVENTS: [&str; 24] = [
    "event",
    "agreement_event",
    "astral_rift_event",
    "bypass_event",
    "carrier_event",
    "colony_event",
    "cosmic_storm_event",
    "cosmic_storm_influence_field_event",
    "country_event",
    "espionage_operation_event",
    "first_contact_event",
    "fleet_event",
    "leader_event",
    "observer_event",
    "planet_event",
    "pop_event",
    "pop_faction_event",
    "pop_group_event",
    "ship_event",
    "situation_event",
    "starbase_event",
    "storm_event",
    "storm_influence_event",
    "system_event",
];

/// Whether `key` fires an event, or defines one in `events/`. The `_event` ending does not say
/// so, because scripted effects such as `pop_lcluster_event` have it too.
pub fn fires_event(key: &str) -> bool {
    EVENTS.iter().any(|event| key.eq_ignore_ascii_case(event))
}

/// What a block that opens no scope of its own does with its body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Wrapper {
    /// Its body runs as if written beside it.
    Same,
    /// Its body runs when its `limit` holds, or no earlier branch's did.
    Branch,
    /// Its body runs by chance, or a number of times the script counts.
    Chance,
    /// Its body is a condition.
    Guard,
    /// Its body is only shown in the tooltip.
    Text,
}

/// What `key`'s block does with its body; `None` where it opens a scope of its own, or is no
/// block that wraps others. A `random_list` weight is its own key, so a number is a chance.
pub(crate) fn wrapper(key: &str) -> Option<Wrapper> {
    Some(match key {
        "immediate" | "after" | "init_effect" | "hidden_effect" => Wrapper::Same,
        "if" | "else_if" | "else" => Wrapper::Branch,
        "random" | "random_list" | "locked_random_list" | "while" => Wrapper::Chance,
        "limit" | "trigger" => Wrapper::Guard,
        "custom_tooltip" | "tooltip" => Wrapper::Text,
        _ if key.parse::<f64>().is_ok() => Wrapper::Chance,
        _ => return None,
    })
}

/// What a [`Wrapper::Chance`] block states of its odds and turns, beside the effects it runs.
pub(crate) const CHANCE_FIELDS: [&str; 3] = ["chance", "count", "modifier"];

/// A guard is read as true, so its body says nothing about what the effect does.
pub(crate) fn is_guard(key: &str) -> bool {
    wrapper(key) == Some(Wrapper::Guard)
}

/// Blocks whose body still runs where the block itself does; every other
/// block opens a scope of its own.
pub(crate) fn keeps_scope(key: &str) -> bool {
    matches!(
        wrapper(key),
        Some(Wrapper::Same | Wrapper::Branch | Wrapper::Chance)
    )
}

/// The blocks that move to a scope of their own, by name.
const LINKS: [&str; 21] = [
    "prev",
    "prevprev",
    "root",
    "from",
    "fromfrom",
    "owner",
    "solar_system",
    "star",
    "capital_scope",
    "orbit",
    "this",
    "controller",
    "fleet",
    "leader",
    "orbital_station",
    "planet",
    "planet_owner",
    "ship",
    "space_owner",
    "species",
    "starbase",
];

/// Whether `key`'s block moves to another scope and runs its body there, rather than being an
/// effect with parameters of its own.
pub(crate) fn opens_scope(key: &str) -> bool {
    LINKS.contains(&key)
        || key.starts_with(EVENT_TARGET)
        || key.starts_with("last_created_")
        || (key != "random_deposit"
            && ["every_", "random_", "ordered_", "any_"]
                .iter()
                .any(|prefix| key.starts_with(prefix)))
}

/// One link of a scope such as `root.owner`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Link {
    This,
    Root,
    /// `prev`, and how many scopes back it steps: `prevprev` is 2.
    Prev(usize),
    /// `from`, and how many events back it steps: `fromfrom` is 2.
    From(usize),
    Owner,
    Planet,
    SolarSystem,
    /// `event_target:name`, by its name as written.
    Target(String),
    /// Any other, in lower case.
    Other(String),
}

const EVENT_TARGET: &str = "event_target:";

/// The links of scope `key`, in order. The `?` at its end asks that the scope exists, and
/// changes nothing about where it leads.
pub(crate) fn scope_links(key: &str) -> Vec<Link> {
    let links = key.trim_end_matches('?').split('.');
    links.map(link).collect()
}

fn link(text: &str) -> Link {
    let lower = text.to_ascii_lowercase();
    let steps = |word: &str| {
        let steps = lower.len() / word.len();
        (steps > 0 && lower == word.repeat(steps)).then_some(steps)
    };
    match lower.as_str() {
        "this" => Link::This,
        "root" => Link::Root,
        "owner" => Link::Owner,
        "planet" => Link::Planet,
        "solar_system" => Link::SolarSystem,
        _ if lower.starts_with(EVENT_TARGET) => Link::Target(text[EVENT_TARGET.len()..].to_owned()),
        _ => (steps("prev").map(Link::Prev))
            .or_else(|| steps("from").map(Link::From))
            .unwrap_or(Link::Other(lower)),
    }
}

/// The event target `value` names when it is `event_target:name` and no link more.
pub(crate) fn event_target(value: &str) -> Option<String> {
    let mut links = scope_links(value).into_iter();
    match (links.next(), links.next()) {
        (Some(Link::Target(name)), None) if !name.is_empty() => Some(name),
        _ => None,
    }
}

/// Bodies that still describe this system, the branches every script walk
/// keeps aside. Anything else (a country, a fleet, an ambient object,
/// another system) is a scope of its own, and a target saved there names
/// that, not the system the walk started in.
const SYSTEM_BODIES: [&str; 7] = [
    "planet",
    "moon",
    "star",
    "solar_system",
    "random_system_planet",
    "every_system_planet",
    "any_system_planet",
];

/// Blocks whose body still describes the system the walk started in: its branches, and its
/// bodies, whose targets and owners are this system's.
pub(crate) fn describes_system(key: &str) -> bool {
    SYSTEM_BODIES.contains(&key) || keeps_scope(key)
}

/// Blocks whose body still runs in the system's own scope: the branches of the scope they are
/// written in, and `solar_system`, which names the system from a body. A body's scope, such as
/// `every_system_planet`, is not one, though it [describes the system](describes_system).
pub(crate) fn keeps_system_scope(key: &str) -> bool {
    keeps_scope(key) || key == "solar_system"
}

/// Blocks whose body runs whenever the block is reached: they keep the scope and are no branch,
/// loop or chance.
pub(crate) fn runs_always(key: &str) -> bool {
    wrapper(key) == Some(Wrapper::Same) || key == "solar_system"
}

/// A scripted effect is called as `key = yes` or `key = { … }`.
pub(crate) fn is_call(node: &Node, src: &[u8]) -> bool {
    match node.scalar_str(src) {
        Some(value) => value == "yes",
        None => true,
    }
}

/// The scope a statement runs in and the one that scope was entered from,
/// which is what `prev` names. Entering `prev` names the scope it was
/// entered from in turn, so stepping back twice arrives where it started.
#[derive(Debug, Clone, Default)]
pub(crate) struct Scopes<T> {
    here: T,
    outer: T,
}

impl<T: Clone + Default> Scopes<T> {
    /// The outermost scope, entered from nothing this walk can name.
    pub(crate) fn new(here: T) -> Self {
        Self {
            here,
            outer: T::default(),
        }
    }
}

impl<T: Clone> Scopes<T> {
    pub(crate) fn here(&self) -> &T {
        &self.here
    }

    pub(crate) fn outer(&self) -> &T {
        &self.outer
    }

    /// The scopes `key`'s body runs in: these, where the block is a branch
    /// of this one; the scope this was entered from, where it is `prev`;
    /// and otherwise the one `opens` names.
    pub(crate) fn descend(&self, key: &str, opens: impl FnOnce() -> T) -> Self {
        if keeps_scope(key) {
            return self.clone();
        }
        match key {
            "prev" => self.entered(self.outer.clone()),
            _ => self.entered(opens()),
        }
    }

    /// One scope further in.
    pub(crate) fn entered(&self, here: T) -> Self {
        Self {
            here,
            outer: self.here.clone(),
        }
    }

    /// The same scope, said more precisely.
    pub(crate) fn refined(&self, here: T) -> Self {
        Self {
            here,
            outer: self.outer.clone(),
        }
    }
}
