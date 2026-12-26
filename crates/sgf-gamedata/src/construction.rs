//! What a megastructure type's construction adds to its system and owner, read from the
//! install, and replayed against a save system to say what an added row of the type should
//! bring with it.
//!
//! A type's build chain is every stage from the first, following the first of each
//! `upgrade_from`, up to the type itself. Each stage's `on_build_start` and
//! `on_build_complete` are walked in turn, through the scripted effects they call with their
//! parameters and the events they fire, one event deep. These effects are kept: a timed
//! modifier added or removed, a deposit added or removed, an owner variable changed, a
//! planet flag set or removed, and a planet's class or size changed. They are kept on the
//! scope they run in: the system, the body the structure is built at, every system planet
//! passing a `limit`, or the owner. Anything else a construction does, such as a planet's
//! model, an event chain or a country modifier, is not written. A kept effect the walk cannot
//! place is listed as unfollowed rather than guessed, and so is a block that is neither a
//! scope nor one of [`UNLISTED`], such as `create_nebula`. Of the class and size changes,
//! only those of the structure's own body are written, and only when the caller asks.
//!
//! What a finished structure does to the shape of its system, the rows and planets it
//! spawns and the ones it removes, is read by [`layout`] from each stage's own definition,
//! kept as [`Construction::script`].

pub mod body_marks;
pub(crate) mod dismantle;
pub mod habitat;
pub mod layout;
pub mod megastructure_views;
mod replay;
pub mod ring_world;
pub mod scenario_megastructure_fits;
pub mod spawned;

pub use replay::Built;

use std::borrow::Cow;

use serde::{Deserialize, Serialize};
use sgf_core::cst::Node;
use ts_rs::TS;

use crate::condition::Condition;
use crate::install::inline_script::may_not_exist;
use crate::install::script::Def;
use crate::install::walk::{self, Branch, Flow, Script, Statement, Visitor};
use crate::scripts::ScriptIndex;
use crate::scripts::event::FIRED_BLOCKS;
use crate::scripts::scope::{
    CHANCE_FIELDS, FlagVerb, Link, Wrapper, fires_event, flag_word, opens_scope, planet_flag,
    scope_links, wrapper,
};

/// How many events deep the walk follows, from the type's own hooks.
const MAX_EVENTS: usize = 1;
/// The hooks of a stage that run as it is built, in the order they run.
const HOOKS: [&str; 2] = ["on_build_start", "on_build_complete"];
/// Effects whose blocks are not listed as left out: a message, the empire's own affairs, a
/// name, a model or a place, and the rows, planets and belts [`layout`] lays out.
const UNLISTED: [&str; 22] = [
    "abort_special_project",
    "add_emitter_to_ideology",
    "add_event_chain_counter",
    "add_opinion_modifier",
    "add_resource",
    "add_tech_progress",
    "add_threat",
    "add_timeline_event",
    "add_victory_score",
    "begin_event_chain",
    "complete_special_project",
    "create_message",
    "get_galaxy_setup_value",
    "give_technology",
    "remove_opinion_modifier",
    "set_asteroid_belt",
    "set_location",
    "set_name",
    "set_planet_entity",
    "set_saved_date",
    "set_surveyed",
    "spawn_planet",
];

/// Whether `key`'s block `node`, for which the walk knows no scope, moves to another all the
/// same.
fn other_scope(key: &str, node: &Node, src: &[u8]) -> bool {
    may_not_exist(node, src) || opens_scope(&key.to_ascii_lowercase())
}

/// Whether `key`'s block, no scope, is an effect to list as left out.
fn unknown_effect(key: &str) -> bool {
    !UNLISTED.contains(&key) && !key.contains("_variable") && flag_word(key).is_none()
}

/// The `exists` a resolved guard asks when it asks that the structure has an owner.
const OWNER_EXISTS: &str = "from";

/// A type's build chain as the effects it keeps, in the order they run.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Construction {
    pub steps: Vec<Step>,
    /// Each kept effect the walk could not place.
    pub unfollowed: Vec<Unfollowed>,
    /// The type's own definition, which [`layout::lay_out`] walks.
    pub script: Option<StageScript>,
}

/// A megastructure type's definition as the install has it.
#[derive(Debug, Clone)]
pub struct StageScript(Def);

impl PartialEq for StageScript {
    fn eq(&self, other: &Self) -> bool {
        self.0.file == other.0.file && self.0.node == other.0.node
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub on: Target,
    pub effect: Effect,
    /// The step runs only when the structure has an owner.
    pub owned: bool,
}

/// A kept effect the walk could not place, said as the script says it.
#[derive(Debug, Clone, PartialEq)]
pub struct Unfollowed {
    pub what: String,
    /// It would run only when the structure has an owner.
    pub owned: bool,
    /// It would change a planet's class or size.
    pub reshapes: bool,
    /// It stands in a `spawn_planet`, which [`layout`] walks as the planet it spawns.
    pub spawned: bool,
    /// It is an effect the editor cannot write, and it runs wherever `behind` holds.
    pub runs: bool,
    /// The bodies it stands behind, as [`Construction::steps`] finds them: it runs only when
    /// each of these holds for one of them.
    pub behind: Vec<Target>,
    /// How many of the steps come before it.
    pub after: usize,
}

/// Where a step runs.
#[derive(Debug, Clone, PartialEq)]
pub enum Target {
    System,
    Owner,
    /// The body the structure is built at, when the condition holds for it.
    Host(Condition),
    /// Every body of the system for which the condition holds.
    Planets(Condition),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    AddModifier {
        modifier: String,
        days: i32,
    },
    RemoveModifier(String),
    AddDeposit(String),
    RemoveDeposit(String),
    /// `change_variable`, or `subtract_variable` as a negative change.
    ChangeVariable {
        variable: String,
        by: f64,
    },
    SetFlag(String),
    RemoveFlag(String),
    /// `set_star_flag`, or `remove_star_flag` when not `set`, on the system.
    StarFlag {
        flag: String,
        set: bool,
    },
    /// `set_country_flag`, or `remove_country_flag` when not `set`, on the owner.
    CountryFlag {
        flag: String,
        set: bool,
    },
    /// `change_pc`: the planet becomes this class.
    ChangeClass(String),
    /// `set_planet_size`.
    SetSize(u32),
}

impl Effect {
    /// Whether the editor writes what this effect leaves.
    fn written(&self) -> bool {
        !matches!(
            self,
            Self::SetFlag(_)
                | Self::RemoveFlag(_)
                | Self::StarFlag { .. }
                | Self::CountryFlag { .. }
        )
    }

    fn reshapes(&self) -> bool {
        matches!(self, Self::ChangeClass(_) | Self::SetSize(_))
    }
}

/// The class and size a type's build chain leaves the planet it is built at.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "MegastructurePlanetChange")]
pub struct PlanetChange {
    /// The class it becomes; `None` when the chain leaves the class alone.
    pub class: Option<String>,
    /// The size it becomes; `None` when the chain leaves the size alone.
    pub size: Option<u32>,
}

/// The walk cannot tell what a build chain does to the class or size of its planet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnsurePlanetChange;

/// Where a line of [`Construction::summary`] lands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum SummaryOn {
    System,
    /// The body the structure is built at.
    Body,
    /// Every planet of the system that passes a condition.
    Planets,
    Owner,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum SummaryKind {
    Modifier,
    Deposit,
}

/// One modifier or deposit the construction leaves, as the editor writes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SummaryLine {
    pub on: SummaryOn,
    pub kind: SummaryKind,
    pub key: String,
    /// A deposit, or a modifier with no end date.
    pub permanent: bool,
    /// It lands only on the bodies that pass a condition, or only when the structure has an
    /// owner.
    pub conditional: bool,
}

impl Target {
    fn summary_on(&self) -> SummaryOn {
        match self {
            Self::System => SummaryOn::System,
            Self::Owner => SummaryOn::Owner,
            Self::Host(_) => SummaryOn::Body,
            Self::Planets(_) => SummaryOn::Planets,
        }
    }

    fn unconditional(&self) -> bool {
        match self {
            Self::System | Self::Owner => true,
            Self::Host(guard) | Self::Planets(guard) => always(guard),
        }
    }
}

/// Whether `condition` holds for any body, as the walk's empty guards build it.
fn always(condition: &Condition) -> bool {
    match condition {
        Condition::Always(holds) => *holds,
        Condition::All(items) => items.iter().all(always),
        Condition::Not(inner) => matches!(&**inner, Condition::Any(items) if items.is_empty()),
        _ => false,
    }
}

impl Construction {
    /// The timed modifiers and deposits the chain adds, in the order it adds them, each once.
    /// An add a later step removes from the same place is left out, and so are the removals
    /// themselves, the owner variables and the flags.
    pub fn summary(&self) -> Vec<SummaryLine> {
        let mut lines: Vec<(SummaryLine, &Target)> = Vec::new();
        for step in &self.steps {
            let (kind, key, days, adds) = match &step.effect {
                Effect::AddModifier { modifier, days } => {
                    (SummaryKind::Modifier, modifier, *days, true)
                }
                Effect::RemoveModifier(modifier) => (SummaryKind::Modifier, modifier, 0, false),
                Effect::AddDeposit(deposit) => (SummaryKind::Deposit, deposit, -1, true),
                Effect::RemoveDeposit(deposit) => (SummaryKind::Deposit, deposit, 0, false),
                _ => continue,
            };
            if !adds {
                lines.retain(|(line, on)| {
                    !(line.kind == kind && line.key == *key && **on == step.on)
                });
                continue;
            }
            let line = SummaryLine {
                on: step.on.summary_on(),
                kind,
                key: key.clone(),
                permanent: days < 0,
                conditional: step.owned || !step.on.unconditional(),
            };
            match lines
                .iter_mut()
                .find(|(seen, on)| seen.kind == kind && seen.key == *key && **on == step.on)
            {
                Some((seen, _)) => *seen = line,
                None => lines.push((line, &step.on)),
            }
        }
        lines.into_iter().map(|(line, _)| line).collect()
    }
}

impl Construction {
    /// The chain without what it lists as unfollowed inside a `spawn_planet`, for an add that
    /// writes the planet as [`layout`] lays it out and lists what that walk leaves out.
    pub fn without_spawned(&self) -> Construction {
        Construction {
            unfollowed: self
                .unfollowed
                .iter()
                .filter(|line| !line.spawned)
                .cloned()
                .collect(),
            ..self.clone()
        }
    }

    /// The class and size the chain leaves the planet the structure is built at, the last of
    /// each it sets; `None` when it changes neither. A change the walk could not place, and
    /// one on the structure's own planet that runs only on a condition or with an owner,
    /// cannot be told. A change to the system's other planets is not counted.
    pub fn planet_change(&self) -> Result<Option<PlanetChange>, UnsurePlanetChange> {
        if self.unfollowed.iter().any(|line| line.reshapes) {
            return Err(UnsurePlanetChange);
        }
        let mut change = PlanetChange {
            class: None,
            size: None,
        };
        for step in self.steps.iter().filter(|step| step.effect.reshapes()) {
            match &step.on {
                Target::Host(guard) if always(guard) && !step.owned => {}
                Target::Planets(_) => continue,
                _ => return Err(UnsurePlanetChange),
            }
            match &step.effect {
                Effect::ChangeClass(class) => change.class = Some(class.clone()),
                Effect::SetSize(size) => change.size = Some(*size),
                _ => {}
            }
        }
        Ok((change.class.is_some() || change.size.is_some()).then_some(change))
    }
}

impl Construction {
    /// The star flags the chain leaves on its system and, when `has_owner`, the flags it leaves
    /// on its owner, each in the order first set: a flag a later step removes is left out.
    pub fn flags_left(&self, has_owner: bool) -> (Vec<String>, Vec<String>) {
        let (mut system, mut owner) = (Vec::new(), Vec::new());
        for step in self.steps.iter().filter(|step| has_owner || !step.owned) {
            let (flags, flag, set) = match (&step.on, &step.effect) {
                (Target::System, Effect::StarFlag { flag, set }) => (&mut system, flag, *set),
                (Target::Owner, Effect::CountryFlag { flag, set }) => (&mut owner, flag, *set),
                _ => continue,
            };
            if !set {
                flags.retain(|held| held != flag);
            } else if !flags.contains(flag) {
                flags.push(flag.clone());
            }
        }
        (system, owner)
    }
}

/// The days of an `add_modifier` as a payload takes them, any negative count being no end
/// as in the game. 0 days is passed on, for the add to refuse.
pub(crate) fn lasting(days: i32) -> Option<u32> {
    u32::try_from(days).ok()
}

/// The scope a walk stands in.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Scope {
    System,
    Owner,
    Megastructure,
    Host(Condition),
    Planets(Condition),
    /// Any other scope, by the key that reached it.
    Other(String),
}

impl Scope {
    fn name(&self) -> String {
        match self {
            Self::System => "the system".to_owned(),
            Self::Owner => "the owner".to_owned(),
            Self::Megastructure => "the megastructure".to_owned(),
            Self::Host(_) => "its body".to_owned(),
            Self::Planets(_) => "the system's planets".to_owned(),
            Self::Other(key) => key.clone(),
        }
    }
}

/// What the build chain `stages` keeps, the type's own stage last, as `scripts` resolve the
/// effects and events it calls.
pub(crate) fn read(stages: &[&Def], scripts: &ScriptIndex) -> Construction {
    let mut out = Construction {
        script: stages.last().map(|own| StageScript((*own).clone())),
        ..Construction::default()
    };
    for stage in stages {
        for hook in HOOKS {
            for record in record(stage, hook, scripts, MAX_EVENTS) {
                match record {
                    Record::Effect(met) => keep(met, &mut out),
                    Record::Note(line) => note(line, &mut out),
                }
            }
        }
    }
    out
}

/// What the walk meets running hook `hook` of `def`, in the order it meets it, following
/// the events it fires `events` deep.
pub(crate) fn record(def: &Def, hook: &str, scripts: &ScriptIndex, events: usize) -> Vec<Record> {
    let mut recorder = Recorder {
        scripts,
        events,
        records: Vec::new(),
    };
    if let Some(block) = def.node.find(hook, &def.src) {
        let at = At {
            scope: Scope::System,
            frame: [
                Scope::System,
                Scope::Owner,
                Scope::Megastructure,
                Scope::Other("fromfromfrom".to_owned()),
            ],
            doubt: None,
            behind: Vec::new(),
            owned: false,
            owner: false,
            spawned: false,
            fields: Fields::None,
            events: 0,
            origin: def.node.key_str(&def.src).unwrap_or_default().to_owned(),
        };
        walk::block(&mut recorder, &Script::of_def(def), &at, block);
    }
    recorder.records
}

/// One thing the walk met.
#[derive(Debug, Clone)]
pub(crate) enum Record {
    Effect(Met),
    /// What the walk cannot read or follow, said as the script says it.
    Note(Unfollowed),
}

/// An effect the walk read, and where it stood.
#[derive(Debug, Clone)]
pub(crate) struct Met {
    pub effect: Effect,
    pub scope: Scope,
    /// Why it may not run, when a condition the walk cannot judge guards it.
    pub doubt: Option<String>,
    /// It runs only when the structure has an owner.
    pub owned: bool,
    /// It stands in the owner's scope, or a scope reached from there.
    pub owner: bool,
    /// It stands in a `spawn_planet`.
    pub spawned: bool,
    /// The stage or event it is in.
    pub origin: String,
}

/// Keep `met`'s effect where it stood, or list why it cannot be.
fn keep(met: Met, out: &mut Construction) {
    let Met {
        effect,
        scope,
        doubt,
        owned,
        spawned,
        origin,
        ..
    } = met;
    let unplaced = |what: String| Unfollowed {
        what: walk::line(&origin, &what),
        owned,
        reshapes: effect.reshapes(),
        spawned,
        runs: false,
        behind: Vec::new(),
        after: 0,
    };
    let target = match (&scope, &effect) {
        (Scope::Owner, Effect::ChangeVariable { .. } | Effect::CountryFlag { .. }) => Target::Owner,
        (Scope::System, Effect::StarFlag { .. }) => Target::System,
        (_, Effect::StarFlag { .. } | Effect::CountryFlag { .. }) => return,
        (Scope::Owner | Scope::Megastructure | Scope::Other(_), _)
        | (_, Effect::ChangeVariable { .. }) => {
            if effect.written() {
                note(unplaced(format!("{effect:?} on {}", scope.name())), out);
            }
            return;
        }
        (Scope::System, Effect::SetFlag(_) | Effect::RemoveFlag(_)) => return,
        (Scope::System, effect) if effect.reshapes() => {
            note(unplaced(format!("{effect:?} on the system")), out);
            return;
        }
        (Scope::System, _) => Target::System,
        (Scope::Host(guard), _) => Target::Host(guard.clone()),
        (Scope::Planets(guard), _) => Target::Planets(guard.clone()),
    };
    if let Some(doubt) = doubt {
        if effect.written() {
            note(unplaced(format!("{effect:?} {doubt}")), out);
        }
        return;
    }
    let owned = owned || target == Target::Owner;
    out.steps.push(Step {
        on: target,
        effect,
        owned,
    });
}

/// List `line` as unfollowed once for each place it stands in, owned only when every path to it
/// is, in a `spawn_planet` only when every path to it is, and marked when any would change a
/// planet's class or size.
fn note(line: Unfollowed, out: &mut Construction) {
    let after = out.steps.len();
    let same = |seen: &&mut Unfollowed| {
        seen.what == line.what
            && seen.runs == line.runs
            && seen.behind == line.behind
            && (line.behind.is_empty() || seen.after == after)
    };
    match out.unfollowed.iter_mut().find(same) {
        Some(seen) => {
            seen.owned &= line.owned;
            seen.spawned &= line.spawned;
            seen.reshapes |= line.reshapes;
        }
        None => out.unfollowed.push(Unfollowed { after, ..line }),
    }
}

/// The walk that records each effect it meets, with where it stands.
struct Recorder<'a> {
    scripts: &'a ScriptIndex,
    /// How many events deep the walk follows.
    events: usize,
    records: Vec<Record>,
}

/// Whether the keys of a block name effects.
#[derive(Clone, Copy, PartialEq)]
enum Fields {
    None,
    /// They are the parameters of an effect, down to the next scope the walk knows.
    Effect,
}

/// Where the recorded walk stands.
#[derive(Clone)]
struct At {
    scope: Scope,
    /// `root`, `from`, `fromfrom` and `fromfromfrom` where the walk stands.
    frame: [Scope; 4],
    /// Why the effects here may not run, when a condition the walk cannot judge guards them.
    doubt: Option<String>,
    /// The body scopes the walk left to stand here, with what guarded them.
    behind: Vec<Target>,
    /// The effects here run only when the structure has an owner: they stand in the
    /// owner's scope, or behind a guard asking that it exists.
    owned: bool,
    /// The effects here stand in the owner's scope, or one reached from it.
    owner: bool,
    /// The effects here stand in a `spawn_planet`.
    spawned: bool,
    fields: Fields,
    events: usize,
    /// The stage or event the walk is in, for what it lists as unfollowed.
    origin: String,
}

impl Visitor for Recorder<'_> {
    type At = At;
    /// The `limit` of each earlier branch of the chain.
    type Chain = Vec<Condition>;

    /// An `if` or `else_if` runs when its `limit` holds and no earlier branch's did; an
    /// `else` when none did.
    fn branch(
        &mut self,
        script: &Script<'_>,
        at: &At,
        branch: Branch,
        node: &Node,
        earlier: &mut Vec<Condition>,
    ) -> Flow {
        let guard = match walk::guards(script, branch, node, earlier, |limit| {
            limit.unwrap_or(Condition::Always(true))
        }) {
            (not_earlier, Some(limit)) => Condition::All(vec![not_earlier, limit]),
            (not_earlier, None) => not_earlier,
        };
        walk::block(self, script, &at.guarded(guard), node);
        Flow::Go
    }

    fn statement(&mut self, script: &Script<'_>, at: &At, statement: Statement<'_>) -> Flow {
        let Statement { key, value, node } = statement;
        let value = value.map(str::to_owned);
        match key {
            "AND" => {
                walk::block(self, script, at, node);
            }
            _ if let Some(wrapper) = wrapper(key) => match wrapper {
                Wrapper::Guard | Wrapper::Text => {}
                Wrapper::Same | Wrapper::Branch => {
                    walk::block(self, script, at, node);
                }
                Wrapper::Chance if node.scalar_span().is_some() => {}
                Wrapper::Chance => {
                    walk::block(self, script, &at.by_chance(key), node);
                }
            },
            _ if CHANCE_FIELDS.contains(&key) => {}
            "switch" => {
                let at = at.by_chance(key);
                for case in node.children() {
                    if case.scalar_span().is_none() {
                        walk::block(self, script, &at, case);
                    }
                }
            }
            "add_modifier" => {
                let effect = match value {
                    Some(modifier) => Some(Effect::AddModifier { modifier, days: -1 }),
                    None => timed(script, node),
                };
                match effect {
                    Some(effect) => self.keep(at, effect),
                    None => self.unfollowed(at, "add_modifier with no modifier or days"),
                }
            }
            "remove_modifier" => self.keep_named(at, value, Effect::RemoveModifier, key),
            "add_deposit" => self.keep_named(at, value, Effect::AddDeposit, key),
            "remove_deposit" => self.keep_named(at, value, Effect::RemoveDeposit, key),
            _ if let Some(verb) = planet_flag(key) => match verb {
                FlagVerb::Set => self.keep_named(at, value, Effect::SetFlag, key),
                FlagVerb::SetTimed => {
                    self.keep_named(at, script.field(node, "flag"), Effect::SetFlag, key);
                }
                FlagVerb::Remove => self.keep_named(at, value, Effect::RemoveFlag, key),
                FlagVerb::Has => {}
            },
            "set_star_flag" => {
                self.keep_named(at, value, |flag| Effect::StarFlag { flag, set: true }, key)
            }
            "remove_star_flag" => {
                self.keep_named(at, value, |flag| Effect::StarFlag { flag, set: false }, key)
            }
            "set_country_flag" => self.keep_named(
                at,
                value,
                |flag| Effect::CountryFlag { flag, set: true },
                key,
            ),
            "remove_country_flag" => self.keep_named(
                at,
                value,
                |flag| Effect::CountryFlag { flag, set: false },
                key,
            ),
            "change_pc" => self.class_change(script, at, node, value),
            "set_planet_size" => match value.and_then(|v| script.number_of(&v)).and_then(size) {
                Some(size) => self.keep(at, Effect::SetSize(size)),
                None => self.note(at, "set_planet_size with a value that is not a size", true),
            },
            "change_variable" | "subtract_variable" => match variable(script, key, node) {
                Some(effect) => self.keep(at, effect),
                None => self.unfollowed(at, &format!("{key} with a value that is not a number")),
            },
            "fire_on_action" => self.unfollowed(at, "fire_on_action"),
            _ if fires_event(key) => self.event(script, at, node),
            _ => {
                if let Some(scope) = at.scope_of(key) {
                    if node.scalar_span().is_none() {
                        let mut inner = at.entering(scope, node, script);
                        if at.starts_unknown(key) {
                            inner.doubt.get_or_insert_with(|| format!("on {key}"));
                        }
                        walk::block(self, script, &inner, node);
                    }
                    return Flow::Go;
                }
                let scripts = self.scripts;
                if !walk::follow(self, scripts, script, at, key, node)
                    && node.scalar_span().is_none()
                {
                    let mut other = at.entering(Scope::Other(key.to_owned()), node, script);
                    other.fields = match at.fields {
                        Fields::None if other_scope(key, node, script.src()) => Fields::None,
                        Fields::None => {
                            if unknown_effect(key) {
                                self.unwritten(at, key);
                            }
                            Fields::Effect
                        }
                        Fields::Effect => Fields::Effect,
                    };
                    other.spawned |= key == "spawn_planet";
                    walk::block(self, script, &other, node);
                }
            }
        }
        Flow::Go
    }
}

impl Recorder<'_> {
    /// Follow an event `node` fires, as deep as the walk follows events.
    fn event(&mut self, script: &Script<'_>, at: &At, node: &Node) {
        let id = node
            .find("id", script.src())
            .and_then(|id| script.value(id))
            .or_else(|| script.value(node));
        let Some(id) = id.map(Cow::into_owned) else {
            return;
        };
        if at.events >= self.events {
            self.unfollowed(at, &format!("event {id}, fired from an event"));
            return;
        }
        if self.scripts.event(&id).is_none() {
            self.unfollowed(
                at,
                &format!("event {id}, which the install does not define"),
            );
            return;
        }
        let Some(event) = self.scripts.event_script(&id) else {
            return;
        };
        let mut inner = at.clone();
        inner.frame = fired_from(script, at, node);
        inner.fields = Fields::None;
        inner.events += 1;
        inner.origin = id;
        let text = event.script(&script.names().globals());
        if let Some(trigger) = event.node().find("trigger", event.src()) {
            inner.scope = inner.frame[0].clone();
            inner = inner.guarded(Condition::in_walk(trigger, &text));
        }
        for block in FIRED_BLOCKS {
            if let Some(effects) = event.node().find(block, event.src()) {
                walk::block(self, &text, &inner, effects);
            }
        }
    }

    /// `change_pc = class`, or the block form with its `class`. The block form that keeps the
    /// planet's model with `inherit_entity = yes` is unfollowed.
    fn class_change(&mut self, script: &Script<'_>, at: &At, node: &Node, value: Option<String>) {
        let class = match value {
            Some(class) => Some(class),
            None if script.field(node, "inherit_entity").as_deref() == Some("yes") => {
                self.note(at, "change_pc keeping the planet's model", true);
                return;
            }
            None => script.field(node, "class"),
        };
        match class.filter(|c| !c.is_empty() && !c.contains('$')) {
            Some(class) => self.keep(at, Effect::ChangeClass(class)),
            None => self.note(at, "change_pc with no plain class", true),
        }
    }

    fn keep_named(
        &mut self,
        at: &At,
        value: Option<String>,
        make: fn(String) -> Effect,
        key: &str,
    ) {
        match value.filter(|v| !v.is_empty() && !v.contains('$')) {
            Some(value) => self.keep(at, make(value)),
            None => self.unfollowed(at, &format!("{key} with no plain value")),
        }
    }

    fn keep(&mut self, at: &At, effect: Effect) {
        self.records.push(Record::Effect(Met {
            effect,
            scope: at.scope.clone(),
            doubt: at.doubt.clone(),
            owned: at.owned,
            owner: at.owner,
            spawned: at.spawned,
            origin: at.origin.clone(),
        }));
    }

    fn unfollowed(&mut self, at: &At, what: &str) {
        self.note(at, what, false);
    }

    fn note(&mut self, at: &At, what: &str, reshapes: bool) {
        self.records.push(Record::Note(Unfollowed {
            reshapes,
            ..at.line(what)
        }));
    }

    /// List effect `key`, which the walk reads and the editor cannot write.
    fn unwritten(&mut self, at: &At, key: &str) {
        self.records.push(Record::Note(Unfollowed {
            runs: at.doubt.is_none(),
            ..at.line(key)
        }));
    }
}

/// The scopes an event is fired from, by the names it gives them after its `root`.
const FIRED_FROM: [&str; 3] = ["from", "fromfrom", "fromfromfrom"];

/// The `root`, `from`, `fromfrom` and `fromfromfrom` of the event `node` fires from `at`: where
/// it stands and what `at` came from, or what its `scopes` names. One past the ones it names,
/// and one the walk knows no scope for, is unknown.
fn fired_from(script: &Script<'_>, at: &At, node: &Node) -> [Scope; 4] {
    let [root, from, fromfrom, _] = at.frame.clone();
    let Some(scopes) = node.find("scopes", script.src()) else {
        return [at.scope.clone(), root, from, fromfrom];
    };
    let named = FIRED_FROM.map(|name| {
        let entry = scopes.children().iter().find(|entry| {
            let key = entry.key_str(script.src());
            key.is_some_and(|key| key.eq_ignore_ascii_case(name))
        });
        let value = entry.and_then(|entry| script.value(entry));
        match value.and_then(|value| at.scope_of(&value.to_ascii_lowercase())) {
            Some(scope) if !matches!(scope, Scope::Other(_)) => scope,
            _ => Scope::Other(name.to_owned()),
        }
    });
    let [from, fromfrom, fromfromfrom] = named;
    [at.scope.clone(), from, fromfrom, fromfromfrom]
}

/// Whether this walk follows scope `key`: one with a capital in it is only listed.
fn followed_as_written(key: &str) -> bool {
    !key.contains(|c: char| c.is_ascii_uppercase())
}

impl At {
    /// `what` as a line of what the walk could not place here.
    fn line(&self, what: &str) -> Unfollowed {
        Unfollowed {
            what: walk::line(&self.origin, what),
            owned: self.owned,
            reshapes: false,
            spawned: self.spawned,
            runs: false,
            behind: self.bodies(),
            after: 0,
        }
    }

    /// The bodies the effects here stand behind: the ones the walk left, and its own scope's.
    fn bodies(&self) -> Vec<Target> {
        let mut bodies = self.behind.clone();
        let own = match &self.scope {
            Scope::Host(guard) => Target::Host(guard.clone()),
            Scope::Planets(guard) => Target::Planets(guard.clone()),
            _ => return bodies,
        };
        if !bodies.contains(&own) {
            bodies.push(own);
        }
        bodies
    }

    /// The walk with `condition` guarding what follows: folded into a body scope's
    /// condition, marking what follows as owned when it only asks that the owner exists,
    /// and otherwise a doubt.
    fn guarded(&self, condition: Condition) -> Self {
        let condition = self.resolved(condition);
        let mut at = self.clone();
        match &mut at.scope {
            Scope::Host(guard) | Scope::Planets(guard) => {
                *guard = Condition::All(vec![guard.clone(), condition]);
            }
            _ => match asks_owner(&condition) {
                Some(owned) => at.owned |= owned,
                None if at.doubt.is_some() => {}
                None => {
                    let mut keys = Vec::new();
                    leaf_keys(&condition, &mut keys);
                    let doubt = format!(
                        "behind a condition on {}: {}",
                        self.scope.name(),
                        keys.join(", ")
                    );
                    at.doubt = Some(doubt);
                }
            },
        }
        at
    }

    /// The walk in the block of `key`, whose effects run by chance, a number of times or in one case
    /// of several.
    fn by_chance(&self, key: &str) -> Self {
        let mut at = self.clone();
        at.doubt.get_or_insert_with(|| format!("in a {key}"));
        at
    }

    /// `condition` with each `exists` answered that names a scope of the walk: the system,
    /// the structure and the planet it is built at always exist, and one that is the owner
    /// becomes `exists = from`, which [`asks_owner`] and a body read as the structure having
    /// an owner.
    fn resolved(&self, condition: Condition) -> Condition {
        match condition {
            Condition::Exists(scope) => match self.scope_of(&scope.to_ascii_lowercase()) {
                Some(Scope::Owner) => Condition::Exists(OWNER_EXISTS.to_owned()),
                Some(Scope::System | Scope::Megastructure | Scope::Host(_)) => {
                    Condition::Always(true)
                }
                _ => Condition::Exists(scope),
            },
            Condition::Not(inner) => Condition::Not(Box::new(self.resolved(*inner))),
            Condition::All(items) => {
                Condition::All(items.into_iter().map(|c| self.resolved(c)).collect())
            }
            Condition::Any(items) => {
                Condition::Any(items.into_iter().map(|c| self.resolved(c)).collect())
            }
            Condition::If { limit, then, other } => Condition::If {
                limit: Box::new(self.resolved(*limit)),
                then: Box::new(self.resolved(*then)),
                other: Box::new(self.resolved(*other)),
            },
            other => other,
        }
    }

    /// The scope a key such as `from`, `fromfrom.planet` or `every_system_planet` leads to,
    /// `None` when it is no scope this walk knows.
    fn scope_of(&self, key: &str) -> Option<Scope> {
        // `root.from` is `from`, which no link before it moves.
        let key = match key.strip_prefix("root.") {
            Some(rest) if rest.starts_with("from") => rest,
            _ => key,
        };
        let mut scope = self.scope.clone();
        let links = scope_links(key);
        if !followed_as_written(key) {
            return (links.len() > 1).then(|| Scope::Other(key.to_owned()));
        }
        for (i, link) in links.iter().enumerate() {
            scope = match (link, &scope) {
                (Link::Root, _) if i == 0 => self.frame[0].clone(),
                (Link::From(back @ 1..=3), _) if i == 0 => self.frame[*back].clone(),
                (Link::This, _) if i == 0 => scope,
                (Link::Planet, Scope::Megastructure) => Scope::Host(Condition::Always(true)),
                (Link::Owner, Scope::Megastructure) => Scope::Owner,
                (
                    Link::SolarSystem,
                    Scope::System | Scope::Megastructure | Scope::Host(_) | Scope::Planets(_),
                ) => Scope::System,
                (Link::Other(name), Scope::System) if name == "every_system_planet" => {
                    Scope::Planets(Condition::Always(true))
                }
                _ if links.len() > 1 => Scope::Other(key.to_owned()),
                _ => return None,
            };
        }
        Some(scope)
    }

    /// Whether scope `key` starts from one of the event's scopes that is unknown.
    fn starts_unknown(&self, key: &str) -> bool {
        let key = key.strip_prefix("root.").unwrap_or(key);
        let first = key.split('.').next().unwrap_or(key);
        let [Link::From(back @ 1..=3)] = scope_links(first)[..] else {
            return false;
        };
        if !followed_as_written(first) {
            return false;
        }
        matches!(&self.frame[back], Scope::Other(name) if FIRED_FROM.contains(&&**name))
    }

    /// The walk inside a block that moves to `scope`, its own `limit` folded in.
    fn entering(&self, scope: Scope, node: &Node, script: &Script<'_>) -> Self {
        let mut at = self.clone();
        if !matches!(scope, Scope::Other(_)) {
            at.fields = Fields::None;
        }
        if scope == Scope::Owner {
            at.owned = true;
            at.owner = true;
        }
        at.behind = self.bodies();
        at.scope = scope;
        match node.find("limit", script.src()) {
            Some(limit) => at.guarded(Condition::in_walk(limit, script)),
            None => at,
        }
    }
}

fn timed(script: &Script<'_>, node: &Node) -> Option<Effect> {
    let modifier = script.field(node, "modifier")?;
    let days = match node.find("days", script.src()) {
        Some(_) => {
            let days = script.number(node, "days")?;
            if days.fract() != 0.0 || days < f64::from(i32::MIN) || days > f64::from(i32::MAX) {
                return None;
            }
            days as i32
        }
        None => -1,
    };
    Some(Effect::AddModifier { modifier, days })
}

fn variable(script: &Script<'_>, key: &str, node: &Node) -> Option<Effect> {
    let variable = script.field(node, "which")?;
    let value = script.number(node, "value")?;
    let by = if key == "subtract_variable" {
        -value
    } else {
        value
    };
    Some(Effect::ChangeVariable { variable, by })
}

/// `value` as a planet size: a whole number from 1.
fn size(value: f64) -> Option<u32> {
    (value >= 1.0 && value.fract() == 0.0 && value <= f64::from(u32::MAX)).then_some(value as u32)
}

/// What a [`At::resolved`] guard asks: `Some(true)` that the owner exists and nothing
/// else, `Some(false)` nothing, `None` something more.
fn asks_owner(condition: &Condition) -> Option<bool> {
    match condition {
        Condition::Always(true) => Some(false),
        Condition::Exists(scope) if scope == OWNER_EXISTS => Some(true),
        Condition::All(items) => items
            .iter()
            .try_fold(false, |owned, item| Some(owned | asks_owner(item)?)),
        Condition::Not(inner) if matches!(&**inner, Condition::Any(items) if items.is_empty()) => {
            Some(false)
        }
        _ => None,
    }
}

fn leaf_keys(condition: &Condition, out: &mut Vec<String>) {
    match condition {
        Condition::All(items) | Condition::Any(items) => {
            items.iter().for_each(|item| leaf_keys(item, out));
        }
        Condition::Not(inner) => leaf_keys(inner, out),
        Condition::If { limit, then, other } => {
            [limit, then, other]
                .iter()
                .for_each(|part| leaf_keys(part, out));
        }
        Condition::Always(_) => {}
        leaf => {
            let key = leaf.key().to_owned();
            if !out.contains(&key) {
                out.push(key);
            }
        }
    }
}
