//! The run through a type's build chain, and what it has laid out so far.

use std::collections::{BTreeMap, BTreeSet};

use sgf_core::cst::Node;

use super::effects::Walk;
use super::{Around, LaidFlag, LaidPlanet, LaidRow, Orbit, Section, SectionStage, SystemLayout};
use crate::GameData;
use crate::construction::HOOKS;
use crate::install::script::{Def, find_deep};
use crate::install::walk::{self, Branch, Flow, Script, Statement, Visitor};
use crate::registries::megastructure_families::variant_stem;
use crate::registries::megastructures::{MegastructureDef, is_ruin};

/// The scripted effect the game ruins a megastructure row with, run in the row's scope.
const RUIN_EFFECT: &str = "set_ruined_megastructure";

/// The suffix of the game's own ruins, which stand before a derelict or destroyed variant of
/// the same working type.
const RUINED: &str = "_ruined";

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Scope {
    System,
    Owner,
    /// A row, by index in `State::rows`.
    Row(usize),
    /// The body the structure stands at.
    Host,
    /// A planet the walk spawned, by index in `State::planets`.
    Planet(usize),
    /// A scope that holds nothing, such as the planet of a row spawned at no body. What runs
    /// there does nothing.
    Nothing,
}

pub(super) struct Row {
    pub(super) laid: LaidRow,
    pub(super) standing: bool,
}

pub(super) struct State<'g> {
    pub(super) gd: &'g GameData,
    pub(super) on_star: bool,
    pub(super) culture: Option<String>,
    pub(super) held_flags: BTreeSet<String>,
    /// Each system variable a script the walk reached sets, with its value when the walk can
    /// follow it.
    pub(super) variables: BTreeMap<String, Option<f64>>,
    /// The structure's own row first, then each spawned one.
    pub(super) rows: Vec<Row>,
    /// Each spawned row by index in `rows`, with where it was spawned.
    pub(super) sections: Vec<(usize, Orbit)>,
    /// The section being taken to its stage.
    pub(super) section: Option<usize>,
    pub(super) planets: Vec<LaidPlanet>,
    pub(super) system_flags: Vec<String>,
    pub(super) host_flags: Vec<LaidFlag>,
    /// Each saved event target, lowercased, with whether it is global.
    pub(super) targets: BTreeMap<String, (Scope, bool)>,
    /// The system flags a script the walk has reached sets or removes. A flag outside them
    /// may stand in the save already, so the walk cannot judge it.
    pub(super) written_flags: BTreeSet<String>,
    pub(super) cleared: bool,
    pub(super) belts_cleared: bool,
    pub(super) host_moons_removed: bool,
    pub(super) unfollowed: Vec<String>,
}

impl<'g> State<'g> {
    /// Run `stage`'s own hooks with row `row` as the structure built.
    pub(super) fn stage(&mut self, stage: &'g MegastructureDef, row: usize) {
        let Some(script) = stage.construction.script.as_ref() else {
            self.note(format!("{}: no definition to walk", stage.key));
            return;
        };
        self.begin(&script.0);
        let text = Script::of_def(&script.0);
        let at = At::new(stage.key.clone(), Scope::System, row);
        for hook in HOOKS {
            if let Some(block) = script.0.node.find(hook, &script.0.src) {
                walk::block(self, &text, &at, block);
            }
        }
    }

    pub(super) fn take(&mut self, row: usize, stage: SectionStage) {
        match stage {
            SectionStage::Spawned => {}
            SectionStage::Built => self.build(row),
            SectionStage::Ruined => {
                self.ruin(row);
            }
            SectionStage::Restored => {
                if self.ruin(row) {
                    self.build(row);
                }
            }
            SectionStage::Damaged => self.damage(row),
        }
    }

    /// Build each stage that upgrades the row in turn, while the row stands.
    pub(super) fn build(&mut self, row: usize) {
        let gd = self.gd;
        let mut seen: Vec<String> = Vec::new();
        while self.rows[row].standing {
            let kind = self.rows[row].laid.kind.clone();
            if seen.contains(&kind) {
                break;
            }
            let upgrades: Vec<&MegastructureDef> = gd
                .structures
                .megastructures
                .iter()
                .filter(|def| def.upgrade_from.contains(&kind))
                .collect();
            let [stage] = upgrades[..] else {
                if upgrades.len() > 1 {
                    let keys: Vec<&str> = upgrades.iter().map(|def| def.key.as_str()).collect();
                    self.note(format!("{kind}: built over by {}", keys.join(", ")));
                } else if seen.is_empty() {
                    self.note(format!("{kind}: no stage builds over it"));
                }
                break;
            };
            seen.push(kind);
            self.stage(stage, row);
            if self.rows[row].standing {
                self.rows[row].laid.kind = stage.key.clone();
            }
        }
    }

    /// Put the row's ruin in its place, `false` when its type has none.
    ///
    /// The game spawns ruins from system initializers, never from a construction, so nothing
    /// in the files says where a ruin stands. The rule here: a ruin no stage is built from
    /// stands where a row of its working type stands, as the registry links the two. Its
    /// working type is the first stage of the row's chain (`ring_world_titanic_ruined` at a
    /// `ringworld_t_3x_segment` frame point), else the stage that spawns that first stage
    /// (`ring_world_ruined` at a `ring_world_2` frame point), else the ruin whose stem, its
    /// variant suffix taken off, is the row's key or begins it before a `_`, the longest stem
    /// first. Of a working type's ruins, the `_ruined` one stands before a derelict or
    /// destroyed one. The ruin has no name and no culture of its own.
    pub(super) fn ruin(&mut self, row: usize) -> bool {
        let kind = self.rows[row].laid.kind.clone();
        let types = &self.gd.structures.megastructures;
        let first = types.first_stage(&kind).map(|stage| stage.key.as_str());
        let ruins: Vec<&MegastructureDef> = types
            .iter()
            .filter(|def| def.upgrade_from.is_empty() && is_ruin(&def.key))
            .collect();
        let pick = |found: Vec<&MegastructureDef>| {
            found
                .into_iter()
                .min_by_key(|def| !def.key.ends_with(RUINED))
                .map(|def| def.key.clone())
        };
        let ruin_of = |working: &dyn Fn(&str) -> bool| {
            pick(
                ruins
                    .iter()
                    .copied()
                    .filter(|def| def.variant_of.as_deref().is_some_and(working))
                    .collect(),
            )
        };
        let spawns_first = |working: &str| {
            types.get(working).is_some_and(|def| {
                first.is_some_and(|f| def.completes.spawned.iter().any(|s| s == f))
            })
        };
        let by_stem = || {
            let stemmed: Vec<(usize, &MegastructureDef)> = ruins
                .iter()
                .filter_map(|def| {
                    let stem = variant_stem(&def.key)?;
                    let rest = kind.strip_prefix(stem)?;
                    (rest.is_empty() || rest.starts_with('_')).then_some((stem.len(), *def))
                })
                .collect();
            let longest = stemmed.iter().map(|(len, _)| *len).max()?;
            pick(
                stemmed
                    .into_iter()
                    .filter(|(len, _)| *len == longest)
                    .map(|(_, def)| def)
                    .collect(),
            )
        };
        let ruin = ruin_of(&|working| Some(working) == first)
            .or_else(|| ruin_of(&spawns_first))
            .or_else(by_stem);
        let Some(ruin) = ruin else {
            self.note(format!("{kind}: no ruined type stands in its place"));
            return false;
        };
        let laid = &mut self.rows[row].laid;
        laid.kind = ruin;
        laid.name = None;
        laid.cultured = false;
        laid.culture = None;
        true
    }

    fn damage(&mut self, row: usize) {
        let gd = self.gd;
        let Some(effect) = gd.scripts.effect(RUIN_EFFECT) else {
            self.note(format!("{RUIN_EFFECT}: the install does not define it"));
            return;
        };
        self.begin(effect);
        let at = At::new(RUIN_EFFECT.to_owned(), Scope::Row(row), row);
        walk::block(self, &Script::of_def(effect), &at, &effect.node);
        if self.rows[row].standing {
            let kind = self.rows[row].laid.kind.clone();
            self.note(format!("{RUIN_EFFECT}: leaves a {kind} row as it is"));
        }
    }

    /// Start a walk of `def`: event targets saved by an earlier one are gone, global ones
    /// aside.
    fn begin(&mut self, def: &Def) {
        self.targets.retain(|_, (_, global)| *global);
        self.learn_flags(def);
    }

    pub(super) fn learn_flags(&mut self, def: &Def) {
        for key in ["set_star_flag", "remove_star_flag"] {
            let mut found = Vec::new();
            find_deep(&def.node, key, &def.src, &mut found);
            self.written_flags.extend(
                found
                    .iter()
                    .filter_map(|node| node.scalar_str(&def.src))
                    .map(str::to_owned),
            );
        }
    }

    pub(super) fn position(&self, scope: Scope) -> Option<Orbit> {
        match scope {
            Scope::Row(row) => Some(self.rows[row].laid.at),
            Scope::Planet(planet) => Some(self.planets[planet].at),
            Scope::Host => Some(Orbit::new(Around::Host, 0.0, 0.0)),
            _ => None,
        }
    }

    pub(super) fn cultured(&self, scope: Scope) -> bool {
        match scope {
            Scope::Owner => true,
            Scope::Row(row) => self.rows[row].laid.cultured,
            _ => false,
        }
    }

    /// Whether `scope` has the structure's culture, and a culture of its own in its place.
    pub(super) fn culture_of(&self, scope: Scope) -> (bool, Option<String>) {
        match scope {
            Scope::Row(row) => (
                self.rows[row].laid.cultured,
                self.rows[row].laid.culture.clone(),
            ),
            _ => (self.cultured(scope), None),
        }
    }

    pub(super) fn note(&mut self, line: String) {
        if !self.unfollowed.contains(&line) {
            self.unfollowed.push(line);
        }
    }

    pub(super) fn finish(self) -> SystemLayout {
        let standing = |row: &Row| row.standing.then(|| row.laid.clone());
        SystemLayout {
            row: standing(&self.rows[0]),
            sections: self
                .sections
                .iter()
                .map(|&(row, at)| Section {
                    at,
                    row: standing(&self.rows[row]),
                })
                .collect(),
            planets: self.planets,
            system_flags: self.system_flags,
            system_variables: self
                .variables
                .into_iter()
                .filter_map(|(name, value)| Some((name, value?)))
                .collect(),
            host_flags: self.host_flags,
            cleared: self.cleared,
            belts_cleared: self.belts_cleared,
            host_moons_removed: self.host_moons_removed,
            unfollowed: self.unfollowed,
        }
    }
}

/// Where the run walk stands.
#[derive(Clone)]
pub(super) struct At {
    /// The scopes entered, `this` last and `prev` before it.
    pub(super) stack: Vec<Scope>,
    /// `root`, `from` and `fromfrom`.
    pub(super) frame: [Scope; 3],
    /// The stage or effect the walk is in, for what it lists as unfollowed.
    pub(super) origin: String,
    /// The planet whose `init_effect` the walk is in.
    pub(super) spawning: Option<usize>,
}

impl At {
    /// A walk standing in `this`, with row `row` as the structure built.
    pub(super) fn new(origin: String, this: Scope, row: usize) -> Self {
        Self {
            stack: vec![this],
            frame: [Scope::System, Scope::Owner, Scope::Row(row)],
            origin,
            spawning: None,
        }
    }
}

impl Visitor for State<'_> {
    type At = At;
    /// An earlier branch of the chain ran, or could not be judged.
    type Chain = bool;

    fn branch(
        &mut self,
        script: &Script<'_>,
        at: &At,
        branch: Branch,
        node: &Node,
        taken: &mut bool,
    ) -> Flow {
        let walk = Walk { script, at };
        match branch {
            Branch::If | Branch::ElseIf => walk.branch(self, node, taken),
            Branch::Else if *taken => Flow::Go,
            Branch::Else => {
                *taken = true;
                walk.block(self, node)
            }
        }
    }

    fn statement(&mut self, script: &Script<'_>, at: &At, statement: Statement<'_>) -> Flow {
        let Statement { key, value, node } = statement;
        Walk { script, at }.statement(self, key, value.map(str::to_owned), node)
    }
}
