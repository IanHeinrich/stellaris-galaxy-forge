//! A trigger block (a `limit`, a `potential`, a weight's `modifier`, a scripted trigger's
//! body) compiled once to the conditions this crate can judge, and judged against what a
//! caller knows: the DLC a save was played with, a body the generator has just made, a
//! scenario system's flags, or what an effect walk has run so far. What the subject cannot
//! answer is unknown, and the connectives fold it in three-valued logic.

use std::collections::BTreeSet;

use sgf_core::cst::Node;

use crate::install::script::Def;
use crate::install::walk::Script;
use crate::registries::scripted_triggers::ScriptedTriggers;

mod compiler;

use compiler::Compiler;

const IF: &str = "if";

/// How deep scripted triggers may call each other before the answer is unknown.
pub(crate) const MAX_DEPTH: usize = 16;

/// How many years the galaxy has played, and how many planets an empire owns.
pub(crate) const YEARS_PASSED: &str = "years_passed";
pub(crate) const OWNED_PLANETS: &str = "num_owned_planets";
/// The keys read as a [`Condition::Count`].
const COUNTED: [&str; 2] = [YEARS_PASSED, OWNED_PLANETS];
/// The scripted trigger that asks whether a councillor has the trait its `TRAIT` names, read as a
/// [`Condition::Is`].
pub(crate) const COUNCIL_TRAIT: &str = "has_trait_in_council";

/// The scopes of a leader that lead to its empire, but for their case.
const EMPIRE_SCOPES: [&str; 2] = ["owner", "from"];
/// The scope of a leader that leads to its species.
const SPECIES_SCOPE: &str = "species";
/// The scope of a leader that leads to the planet it is on.
pub(crate) const PLANET_SCOPE: &str = "planet";

/// Whether `key` is one of [`EMPIRE_SCOPES`].
pub(crate) fn is_empire_scope(key: &str) -> bool {
    EMPIRE_SCOPES
        .iter()
        .any(|scope| key.eq_ignore_ascii_case(scope))
}

/// Whether `key` leads from a leader to its empire, its species or its planet.
pub(crate) fn is_leader_scope(key: &str) -> bool {
    is_empire_scope(key) || key == SPECIES_SCOPE || key == PLANET_SCOPE
}

#[derive(Debug, Clone, PartialEq)]
pub enum Condition {
    /// `always = yes` or `no`.
    Always(bool),
    /// `host_has_dlc = "…"`, named as the save's `required_dlcs` names it.
    HostDlc(String),
    /// A scripted trigger by name, `= yes` or `= no`.
    Call(String, bool),
    StarFlag(String),
    GlobalFlag(String),
    /// `is_country_type = …`.
    CountryType(String),
    /// `exists = …`: `starbase`, `event_target:name`, or another scope.
    Exists(String),
    InsideNebula(bool),
    PlanetClass(String),
    /// `uses_district_set = …`: the district set of the planet's class.
    DistrictSet(String),
    /// `is_star_class = sc_…`: the class of the system's star.
    StarClass(String),
    Climate(String),
    Star(bool),
    PrimaryStar(bool),
    Moon(bool),
    Asteroid(bool),
    Colonizable(bool),
    Size(Comparison, f64),
    /// `num_modifiers`: how many planet features the planet has.
    Modifiers(Comparison, f64),
    HasDeposit(String),
    /// `has_modifier = …`: a timed or permanent modifier of the subject.
    HasModifier(String),
    /// `has_planet_flag = …`, or `has_carrier_flag = …`.
    PlanetFlag(String),
    /// `has_deposit_for = …`: a deposit worked by that station class.
    DepositFor(String),
    /// `is_megastructure_type = …`, read in an effect walk.
    MegastructureType(String),
    /// `graphical_culture = …`, read in an effect walk.
    GraphicalCulture(String),
    /// `check_variable = { which = … value > … }`, read in an effect walk.
    CheckVariable {
        which: String,
        cmp: Comparison,
        value: f64,
    },
    /// `has_trait = …` and the other checks of [`NAMED`], by key and value.
    Is(String, String),
    /// How many of something an empire has, by one of the keys of [`COUNTED`].
    Count(String, Comparison, f64),
    /// A block under any other key, read in an effect walk, or under one of [`EMPIRE_SCOPES`],
    /// [`SPECIES_SCOPE`] or [`PLANET_SCOPE`] anywhere: the scope the key leads to, and what
    /// must hold there.
    Scoped(String, Box<Condition>),
    Not(Box<Condition>),
    All(Vec<Condition>),
    Any(Vec<Condition>),
    /// `if = { limit = { … } … }`: what `then` asks where `limit` holds, else what `other` asks,
    /// which is the next `else_if` or `else`, or nothing when there is none.
    If {
        limit: Box<Condition>,
        then: Box<Condition>,
        other: Box<Condition>,
    },
    /// Any other condition, by its key: a cluster, the galaxy's setup, a neighbour.
    Unknown(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Comparison {
    Less,
    LessOrEqual,
    Greater,
    GreaterOrEqual,
    Equal,
    NotEqual,
}

impl Comparison {
    fn parse(op: &str) -> Option<Self> {
        Some(match op {
            "<" => Self::Less,
            "<=" => Self::LessOrEqual,
            ">" => Self::Greater,
            ">=" => Self::GreaterOrEqual,
            "=" | "==" | "?=" => Self::Equal,
            "!=" => Self::NotEqual,
            _ => return None,
        })
    }

    pub fn holds(self, left: f64, right: f64) -> bool {
        match self {
            Self::Less => left < right,
            Self::LessOrEqual => left <= right,
            Self::Greater => left > right,
            Self::GreaterOrEqual => left >= right,
            Self::Equal => left == right,
            Self::NotEqual => left != right,
        }
    }
}

/// What a condition is judged against.
pub trait Subject {
    /// The answer to a condition that is no connective, or a call when there are no
    /// [`Self::triggers`]; `None` when this subject cannot judge it.
    fn leaf(&self, leaf: &Condition) -> Option<bool>;

    /// What a [`Condition::Scoped`] block under `key` is judged against; `None` leaves the
    /// block to [`Self::leaf`].
    fn scope(&self, _key: &str) -> Option<&dyn Subject> {
        None
    }

    /// The scripted triggers a call is judged through.
    fn triggers(&self) -> Option<&ScriptedTriggers> {
        None
    }

    /// Whether the scripted trigger `name` holds, where this subject knows it without the
    /// conditions the trigger writes, some of which it could not judge.
    fn known_trigger(&self, _name: &str) -> Option<bool> {
        None
    }
}

impl Condition {
    /// A block's keyed children, all of which must hold, with numbers as written; a guard
    /// written as a scalar is unknown.
    pub fn compile(node: &Node, src: &[u8]) -> Self {
        Compiler {
            src,
            number: &|text| text.parse().ok(),
            walk: None,
        }
        .block(node, &[])
    }

    /// A block of an effect script as a walk standing in `script` reads it: its keys and
    /// values with the walk's parameters put in, its numbers as the file names them, the
    /// leaves only a walk judges read, and each block under another key kept as a
    /// [`Self::Scoped`].
    pub(crate) fn in_walk(node: &Node, script: &Script<'_>) -> Self {
        Compiler {
            src: script.src(),
            number: &|text| script.number_of(text),
            walk: Some(script),
        }
        .block(node, &[])
    }

    /// A definition's block, its `@variables` substituted.
    pub(crate) fn of_def(node: &Node, def: &Def) -> Self {
        Self::of_def_without(node, def, &[])
    }

    /// A definition's block but its children keyed `skip`: a weight `modifier`'s conditions
    /// beside its `factor` and `add`.
    pub(crate) fn of_def_without(node: &Node, def: &Def, skip: &[&str]) -> Self {
        Compiler {
            src: &def.src,
            number: &|text| def.number_of(text),
            walk: None,
        }
        .block(node, skip)
    }

    /// `Some` when `subject` settles it, `None` when a condition it cannot judge could
    /// change the answer.
    pub fn evaluate(&self, subject: &dyn Subject) -> Option<bool> {
        self.judge(subject, 0)
    }

    fn judge(&self, s: &dyn Subject, depth: usize) -> Option<bool> {
        match self {
            Self::Always(holds) => Some(*holds),
            Self::Not(inner) => inner.judge(s, depth).map(|holds| !holds),
            Self::All(items) => settle(items, s, depth, false),
            Self::Any(items) => settle(items, s, depth, true),
            Self::If { limit, then, other } => match limit.judge(s, depth) {
                Some(true) => then.judge(s, depth),
                Some(false) => other.judge(s, depth),
                None => then
                    .judge(s, depth)
                    .filter(|holds| other.judge(s, depth) == Some(*holds)),
            },
            Self::Call(name, want) => {
                if let Some(holds) = s.known_trigger(name) {
                    return Some(holds == *want);
                }
                let Some(called) = s.triggers().and_then(|triggers| triggers.get(name)) else {
                    return s.leaf(self);
                };
                if depth >= MAX_DEPTH {
                    return None;
                }
                called
                    .condition
                    .judge(s, depth + 1)
                    .map(|holds| holds == *want)
            }
            Self::Scoped(key, inner) => match s.scope(key) {
                Some(there) => inner.judge(there, depth),
                None => s.leaf(self),
            },
            leaf => s.leaf(leaf),
        }
    }

    /// The keys of every condition `subject` cannot judge, through the scripted triggers it
    /// calls; a call to a trigger the install does not define counts by its name.
    pub fn unknown_keys(&self, subject: &dyn Subject, out: &mut BTreeSet<String>) {
        self.collect_unknown(subject, &mut BTreeSet::new(), out);
    }

    fn collect_unknown(
        &self,
        subject: &dyn Subject,
        seen: &mut BTreeSet<String>,
        out: &mut BTreeSet<String>,
    ) {
        match self {
            Self::Always(_) => {}
            Self::Not(inner) => inner.collect_unknown(subject, seen, out),
            Self::All(items) | Self::Any(items) => {
                for item in items {
                    item.collect_unknown(subject, seen, out);
                }
            }
            Self::If { limit, then, other } => {
                for part in [limit, then, other] {
                    part.collect_unknown(subject, seen, out);
                }
            }
            Self::Call(name, _) if subject.triggers().is_some() => {
                match subject.triggers().and_then(|t| t.get(name)) {
                    Some(called) => {
                        if seen.insert(name.clone()) {
                            called.condition.collect_unknown(subject, seen, out);
                        }
                    }
                    None => {
                        if subject.leaf(self).is_none() {
                            out.insert(name.clone());
                        }
                    }
                }
            }
            leaf => {
                if subject.leaf(leaf).is_none() {
                    out.insert(leaf.key().to_owned());
                }
            }
        }
    }

    /// Whether the condition, or a scripted trigger it calls, looks for `leaf` to hold, or not to
    /// when not `holding`.
    pub(crate) fn looks_for(
        &self,
        leaf: &Condition,
        holding: bool,
        triggers: &ScriptedTriggers,
    ) -> bool {
        self.reads(leaf, holding, triggers, 0)
    }

    fn reads(
        &self,
        leaf: &Condition,
        holding: bool,
        triggers: &ScriptedTriggers,
        depth: usize,
    ) -> bool {
        match self {
            Self::Not(inner) => inner.reads(leaf, !holding, triggers, depth),
            Self::All(items) | Self::Any(items) => items
                .iter()
                .any(|item| item.reads(leaf, holding, triggers, depth)),
            Self::If { limit, then, other } => {
                limit.reads(leaf, holding, triggers, depth)
                    || then.reads(leaf, holding, triggers, depth)
                    || other.reads(leaf, holding, triggers, depth)
            }
            Self::Scoped(_, inner) => inner.reads(leaf, holding, triggers, depth),
            Self::Call(name, want) if depth < MAX_DEPTH => {
                triggers.get(name).is_some_and(|called| {
                    (called.condition).reads(leaf, holding == *want, triggers, depth + 1)
                })
            }
            read => holding && read == leaf,
        }
    }

    /// Hand every condition in it that is no connective to `each`, and those of the scripted
    /// triggers it calls, each trigger once. A [`Self::Scoped`] block is handed over whole.
    pub(crate) fn leaves(&self, triggers: &ScriptedTriggers, each: &mut dyn FnMut(&Condition)) {
        self.visit(triggers, &mut BTreeSet::new(), each);
    }

    fn visit(
        &self,
        triggers: &ScriptedTriggers,
        seen: &mut BTreeSet<String>,
        each: &mut dyn FnMut(&Condition),
    ) {
        match self {
            Self::Not(inner) => inner.visit(triggers, seen, each),
            Self::All(items) | Self::Any(items) => {
                for item in items {
                    item.visit(triggers, seen, each);
                }
            }
            Self::If { limit, then, other } => {
                for part in [limit, then, other] {
                    part.visit(triggers, seen, each);
                }
            }
            Self::Call(name, _) => {
                each(self);
                if seen.insert(name.clone())
                    && let Some(called) = triggers.get(name)
                {
                    called.condition.visit(triggers, seen, each);
                }
            }
            leaf => each(leaf),
        }
    }

    /// Every DLC the condition names, directly or through a trigger that checks nothing
    /// else.
    pub(crate) fn dlcs(&self, triggers: &ScriptedTriggers, out: &mut Vec<String>) {
        let named = match self {
            Self::HostDlc(dlc) => Some(dlc.clone()),
            Self::Call(name, _) => triggers.get(name).and_then(|t| t.host_dlc.clone()),
            Self::Not(inner) => return inner.dlcs(triggers, out),
            Self::All(items) | Self::Any(items) => {
                return items.iter().for_each(|c| c.dlcs(triggers, out));
            }
            Self::If { limit, then, other } => {
                return [limit, then, other]
                    .iter()
                    .for_each(|c| c.dlcs(triggers, out));
            }
            _ => None,
        };
        if let Some(dlc) = named
            && !out.contains(&dlc)
        {
            out.push(dlc);
        }
    }

    /// The script key this condition is written with.
    pub fn key(&self) -> &str {
        match self {
            Self::Always(_) => "always",
            Self::HostDlc(_) => "host_has_dlc",
            Self::Call(name, _)
            | Self::Unknown(name)
            | Self::Is(name, _)
            | Self::Count(name, ..)
            | Self::Scoped(name, _) => name,
            Self::StarFlag(_) => "has_star_flag",
            Self::GlobalFlag(_) => "has_global_flag",
            Self::CountryType(_) => "is_country_type",
            Self::Exists(_) => "exists",
            Self::InsideNebula(_) => "is_inside_nebula",
            Self::PlanetClass(_) => "is_planet_class",
            Self::DistrictSet(_) => "uses_district_set",
            Self::StarClass(_) => "is_star_class",
            Self::Climate(_) => "has_climate",
            Self::Star(_) => "is_star",
            Self::PrimaryStar(_) => "is_primary_star",
            Self::Moon(_) => "is_moon",
            Self::Asteroid(_) => "is_asteroid",
            Self::Colonizable(_) => "is_colonizable",
            Self::Size(..) => "planet_size",
            Self::Modifiers(..) => "num_modifiers",
            Self::HasDeposit(_) => "has_deposit",
            Self::HasModifier(_) => "has_modifier",
            Self::PlanetFlag(_) => "has_planet_flag",
            Self::DepositFor(_) => "has_deposit_for",
            Self::MegastructureType(_) => "is_megastructure_type",
            Self::GraphicalCulture(_) => "graphical_culture",
            Self::CheckVariable { .. } => "check_variable",
            Self::Not(_) => "NOT",
            Self::All(_) => "AND",
            Self::Any(_) => "OR",
            Self::If { .. } => IF,
        }
    }
}

/// Kleene logic: `deciding` (`false` for `All`, `true` for `Any`) settles the connective
/// outright; otherwise an unknown item leaves it unknown.
fn settle(items: &[Condition], s: &dyn Subject, depth: usize, deciding: bool) -> Option<bool> {
    let mut unknown = false;
    for item in items {
        match item.judge(s, depth) {
            Some(holds) if holds == deciding => return Some(deciding),
            Some(_) => {}
            None => unknown = true,
        }
    }
    (!unknown).then_some(!deciding)
}

/// What the connective `key` makes of its items, its case as the game ignores it. A
/// `hidden_trigger` is an `AND` the game's tooltip leaves out.
fn connective(key: &str) -> Option<fn(Vec<Condition>) -> Condition> {
    let make: fn(Vec<Condition>) -> Condition = match key.to_ascii_uppercase().as_str() {
        "AND" | "HIDDEN_TRIGGER" => Condition::All,
        "OR" => Condition::Any,
        "NOT" | "NOR" => |items| Condition::Not(Box::new(Condition::Any(items))),
        "NAND" => |items| Condition::Not(Box::new(Condition::All(items))),
        _ => return None,
    };
    Some(make)
}

/// Whether the connective `key` negates its items: `NOT`, `NOR` and `NAND`.
pub(crate) fn negates(key: &str) -> bool {
    connective(key).is_some_and(|make| matches!(make(Vec::new()), Condition::Not(_)))
}
