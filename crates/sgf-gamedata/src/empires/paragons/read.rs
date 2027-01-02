//! The scripts that make a named leader and hire them out, followed statement by statement: what
//! each species and leader is made with, which event targets name them, and what the option that
//! hires one does besides.

mod hire;
mod leader;

use std::collections::HashMap;
use std::sync::Arc;

use sgf_core::cst::Node;

use super::find::{HIRE, tagged};
use super::made::{Case, Hire, Made, Species};
use crate::GameData;
use crate::install::walk::{self, Branch, Flow, Script, Statement, Visitor};
use crate::scripts::event::OPTION_FIELDS;
use crate::scripts::scope::{Link, SAVES_TARGET, Wrapper, scope_links, wrapper};

/// The most statements read to make a leader, and again to hire them and for what that fires. The base game's longest is
/// under a thousand.
pub(super) const STATEMENTS: usize = 20_000;

/// What puts a ship or an army away.
const PUTS_AWAY: [&str; 3] = ["delete_fleet", "delete_ship", "remove_army"];

/// What an event before the hire does that a save keeps, beside the variables.
const KEPT: [&str; 5] = [
    "add_deposit",
    "remove_country_flag",
    "remove_global_flag",
    "set_country_flag",
    "set_global_flag",
];

/// What names the empire's own species from the event that offers a leader.
const OWN_SPECIES: &str = "owner_main_species";

/// The scopes that name the capital when they are limited to it.
const OWNED_WORLDS: [&str; 4] = [
    "every_owned_colony",
    "every_owned_planet",
    "random_owned_colony",
    "random_owned_planet",
];

/// What opens another scope, beside the `random_`, `every_` and `ordered_` ones and any reached
/// through a dot.
const SCOPES: [&str; 16] = [
    "capital_scope",
    "controller",
    "federation",
    "fleet",
    "from",
    "fromfrom",
    "fromfromfrom",
    "fromfromfromfrom",
    "leader",
    "orbit",
    "owner",
    "planet",
    "prev",
    "ruler",
    "ship",
    "solar_system",
];

/// What an event target names.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Thing {
    Species(Vec<usize>),
    Leader(usize),
}

/// What the statements read so far have made.
#[derive(Debug, Clone, Default)]
pub(super) struct World {
    pub(super) species: Vec<Species>,
    pub(super) leaders: Vec<Made>,
    pub(super) targets: HashMap<String, Thing>,
    pub(super) last_species: Vec<usize>,
    pub(super) last_leader: Option<usize>,
    /// How many branches were walked.
    pub(super) branches: usize,
    /// The branches that are a random list or a case of one, where a roll alone decides.
    pub(super) cases: HashMap<usize, Case>,
    /// What was done before the hire that a save keeps.
    pub(super) before: Hire,
    /// More than [`STATEMENTS`] were met, so not all of them were read.
    pub(super) lost: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Scope {
    /// The empire the event is for.
    Empire,
    /// The capital of that empire.
    Capital,
    Species(usize),
    Leader(usize),
    Other,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct At {
    pub(super) scope: Scope,
    /// The event's own scope.
    pub(super) root: Scope,
    /// The branch it stands in, each numbered as it is met; 0 outside any, where a statement
    /// runs whatever the game holds.
    pub(super) branch: usize,
}

impl At {
    pub(super) fn of_event(event: &Node, src: &[u8]) -> Self {
        let scope = match event.key_str(src) {
            Some("country_event") => Scope::Empire,
            _ => Scope::Other,
        };
        Self {
            scope,
            root: scope,
            branch: 0,
        }
    }

    pub(super) fn within(self, scope: Scope) -> Self {
        Self { scope, ..self }
    }

    pub(super) fn conditional(self) -> bool {
        self.branch != 0
    }

    /// Whether what stands here may not happen to something made in branch `made`.
    pub(super) fn conditional_for(self, made: usize) -> bool {
        self.conditional() && self.branch != made
    }
}

pub(super) struct Reader<'a> {
    pub(super) gd: &'a GameData,
    pub(super) world: World,
    /// What the option being walked does; `None` in the blocks that make the leader.
    pub(super) hire: Option<Hire>,
    /// The leaders made as they stood before that option.
    pub(super) offered: Vec<Made>,
    /// A ship or an army was put away.
    pub(super) put_away: bool,
    /// The leader being made, whose own `effect` is read.
    pub(super) making: Option<usize>,
    /// The scripted effects being walked, the outermost first.
    pub(super) calls: Vec<String>,
    pub(super) statements: usize,
}

/// The classes of the empire's own species that take the last chance from `case`, one of a random
/// list, with `modifier = { factor = 0 owner_main_species = { is_species_class = … } }`; `None`
/// when it has a modifier of any other kind.
fn barred(script: &Script<'_>, case: &Node) -> Option<Vec<String>> {
    let modifiers = fields(script, case).into_iter();
    let modifiers = modifiers.filter(|(key, ..)| key == "modifier");
    modifiers
        .map(|(_, _, modifier)| {
            let none = script.number(modifier, "factor") == Some(0.0);
            let mut guards = fields(script, modifier);
            guards.retain(|(key, ..)| key != "factor");
            let [(key, _, own)] = guards.as_slice() else {
                return None;
            };
            match fields(script, own).as_slice() {
                [(is, class, _)] if none && key == OWN_SPECIES && is == "is_species_class" => {
                    class.clone()
                }
                _ => None,
            }
        })
        .collect()
}

/// Whether scope `key = node` is that of the empire's world which is its capital, and no other.
fn is_capital(script: &Script<'_>, key: &str, node: &Node) -> bool {
    let limits = node.find("limit", script.src());
    let limits = limits
        .map(|limit| fields(script, limit))
        .unwrap_or_default();
    OWNED_WORLDS.contains(&key)
        && matches!(limits.as_slice(), [(limit, Some(yes), _)] if limit == "is_capital" && yes == "yes")
}

impl<'a> Reader<'a> {
    pub(super) fn new(gd: &'a GameData, world: World) -> Self {
        Self {
            gd,
            world,
            hire: None,
            offered: Vec::new(),
            put_away: false,
            making: None,
            calls: Vec::new(),
            statements: 0,
        }
    }

    /// `at` in a branch of its own.
    fn sometimes(&mut self, at: &At) -> At {
        self.world.branches += 1;
        At {
            branch: self.world.branches,
            ..*at
        }
    }

    pub(super) fn blocks(&mut self, script: &Script<'_>, at: &At, event: &Node, blocks: &[&str]) {
        for block in blocks {
            for effects in event.find_all(block, script.src()) {
                walk::block(self, script, at, effects);
            }
        }
    }

    /// Walk event `id`, fired for `leader` when it is one of a leader, each of its options as a
    /// branch of its own, without those that hire when `before_hire`; `None` when no script
    /// defines it.
    pub(super) fn event(
        &mut self,
        id: &str,
        leader: Option<usize>,
        before_hire: bool,
    ) -> Option<()> {
        let found = self.gd.scripts.event_script(id)?;
        let (event, src) = (found.node(), found.src());
        let script = found.script(&self.gd.variables);
        let mut at = At::of_event(event, src);
        if let (Some("leader_event"), Some(leader)) = (event.key_str(src), leader) {
            at.root = Scope::Leader(leader);
            at.scope = at.root;
        }
        self.blocks(&script, &at, event, &["immediate"]);
        let hires = tagged(event, HIRE, src);
        for option in event.find_all("option", src) {
            if !(before_hire && hires.iter().any(|hire| std::ptr::eq(*hire, option))) {
                let at = self.sometimes(&at);
                walk::block(self, &script, &at, option);
            }
        }
        self.blocks(&script, &at, event, &["after"]);
        Some(())
    }

    /// Count one more statement; `false` past the most read.
    fn reads_on(&mut self) -> bool {
        self.statements += 1;
        let reads = self.statements <= STATEMENTS;
        self.world.lost |= !reads;
        reads
    }

    /// Whether effect `key` changes a variable of the scope it stands in.
    pub(super) fn changes_variable(&self, key: &str) -> bool {
        key.contains("variable") && self.gd.scripts.effect(key).is_none()
    }

    /// The scope `key` leads to, `None` when it names none.
    fn scope_of(&self, at: &At, key: &str) -> Option<Scope> {
        let last_of = |species: &[usize]| {
            let last = species.last();
            last.map_or(Scope::Other, |last| Scope::Species(*last))
        };
        Some(match scope_links(key).as_slice() {
            [Link::Target(target)] => match self.world.targets.get(target) {
                Some(Thing::Leader(leader)) => Scope::Leader(*leader),
                Some(Thing::Species(species)) => last_of(species),
                None => Scope::Other,
            },
            [Link::This] => at.scope,
            [Link::Root] => at.root,
            [Link::Root, Link::Owner] => Scope::Empire,
            [Link::Owner] if at.scope != Scope::Other || at.root == Scope::Other => Scope::Empire,
            [Link::Prev(2..) | Link::From(5..)] => return None,
            [Link::Other(name)] => match name.as_str() {
                "capital_scope" if at.scope == Scope::Empire => Scope::Capital,
                "last_created_leader" => {
                    (self.world.last_leader).map_or(Scope::Other, Scope::Leader)
                }
                "last_created_species" => last_of(&self.world.last_species),
                name if SCOPES.contains(&name)
                    || name.contains(':')
                    || ["random_", "every_", "ordered_", "last_created_"]
                        .iter()
                        .any(|start| name.starts_with(start)) =>
                {
                    Scope::Other
                }
                _ => return None,
            },
            _ => Scope::Other,
        })
    }
}

/// Each statement of `node` its parameter blocks keep: its key, empty for a bare value, and its
/// value, `None` for a block.
pub(super) fn fields<'n>(
    script: &Script<'_>,
    node: &'n Node,
) -> Vec<(String, Option<String>, &'n Node)> {
    script
        .children(node)
        .into_iter()
        .map(|kept| {
            let key = script.kept_key(&kept).unwrap_or_default().into_owned();
            let value = script.kept_value(&kept).map(|value| value.into_owned());
            (key, value, kept.node)
        })
        .collect()
}

impl Visitor for Reader<'_> {
    type At = At;
    type Chain = ();

    fn branch(&mut self, script: &Script<'_>, at: &At, _: Branch, node: &Node, _: &mut ()) -> Flow {
        if !self.reads_on() {
            return Flow::Break;
        }
        let at = self.sometimes(at);
        walk::block(self, script, &at, node);
        Flow::Go
    }

    fn statement(&mut self, script: &Script<'_>, at: &At, statement: Statement<'_>) -> Flow {
        if !self.reads_on() {
            return Flow::Break;
        }
        let Statement { key, value, node } = statement;
        match key {
            "hidden_effect" => {
                walk::block(self, script, at, node);
            }
            "random_list" | "locked_random_list" => {
                let within = self.world.cases.get(&at.branch).cloned();
                let at_list = self.sometimes(at);
                let own = Case {
                    list: at_list.branch,
                    barred: Vec::new(),
                };
                let alone = within.or_else(|| (!at.conditional()).then_some(own));
                self.world
                    .cases
                    .extend(alone.map(|case| (at_list.branch, case)));
                walk::block(self, script, &at_list, node);
            }
            "random" | "while" => {
                let at = self.sometimes(at);
                walk::block(self, script, &at, node);
            }
            "switch" => {
                for (key, _, case) in fields(script, node) {
                    if key != "trigger" {
                        let at = self.sometimes(at);
                        walk::block(self, script, &at, case);
                    }
                }
            }
            // Said in an option or beside a chance, and no effect in either.
            "modifier" => {}
            _ if OPTION_FIELDS.contains(&key) => {}
            _ if matches!(wrapper(key), Some(Wrapper::Guard | Wrapper::Text)) => {}
            // One case of a random list.
            _ if key.parse::<f64>().is_ok() => {
                let list = self.world.cases.get(&at.branch).cloned();
                let at = self.sometimes(at);
                if let (Some(mut case), Some(barred)) = (list, barred(script, node)) {
                    case.barred.extend(barred);
                    self.world.cases.insert(at.branch, case);
                }
                walk::block(self, script, &at, node);
            }
            "create_species" => self.create_species(script, at, node),
            "create_leader" => {
                let leader = self.create_leader(script, at, node);
                self.hires(leader);
            }
            "clone_leader" => self.clone_leader(script, at, node),
            "assign_leader" | "set_leader" => {
                if let Some(leader) = self.leader_named(value.unwrap_or_default()) {
                    self.hires(leader);
                }
                if let Some(hire) = &mut self.hire {
                    hire.ship = true;
                }
            }
            _ if SAVES_TARGET.contains(&key) => {
                if let Some(name) = value {
                    self.save_target(at, key, name.to_owned());
                }
            }
            _ => self.other(script, at, &statement),
        }
        Flow::Go
    }
}

impl Reader<'_> {
    /// A statement that makes, names or hires no leader.
    fn other(&mut self, script: &Script<'_>, at: &At, statement: &Statement<'_>) {
        let Statement { key, node, .. } = *statement;
        self.put_away |= PUTS_AWAY.contains(&key);
        if let Scope::Leader(leader) = at.scope
            && self.on_leader(script, at, leader, statement)
        {
            return;
        }
        if let Some(mut hire) = self.hire.take() {
            let known = self.on_hire(script, at, statement, &mut hire);
            self.hire = Some(hire);
            if known {
                // What a new ship's own effect does tells whom it carries.
                if let ("create_fleet", Some(effect)) = (key, node.find("effect", script.src())) {
                    walk::block(self, script, &at.within(Scope::Other), effect);
                }
                return;
            }
        }
        let counts = at.scope == Scope::Empire && self.changes_variable(key);
        if self.hire.is_none() && (counts || KEPT.contains(&key)) {
            self.before_hire(script, at, statement);
            return;
        }
        if let Some(mut scope) = self.scope_of(at, key) {
            if at.scope == Scope::Empire && is_capital(script, key, node) {
                scope = Scope::Capital;
            }
            if node.scalar_span().is_none() {
                let hands_over =
                    scope == Scope::Other && node.find("set_owner", script.src()).is_some();
                if hands_over {
                    self.leader_named(key);
                }
                walk::block(self, script, &at.within(scope), node);
            }
            return;
        }
        if !self.calls.iter().any(|call| call == key) {
            let scripts = Arc::clone(&self.gd.scripts);
            self.calls.push(key.to_owned());
            let followed = walk::follow(self, &scripts, script, at, key, node);
            self.calls.pop();
            if followed {
                return;
            }
        }
        self.leave_out(script, at, statement);
    }
}
