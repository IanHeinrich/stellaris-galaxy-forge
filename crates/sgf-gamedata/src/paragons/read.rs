//! The scripts that make a named leader and hire them out, followed statement by statement: what
//! each species and leader is made with, which event targets name them, and what the option that
//! hires one does besides.

use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::Arc;

use sgf_core::cst::Node;

use crate::GameData;
use crate::install::script::{Names, find_deep, whole};
use crate::install::walk::{self, Branch, Flow, Scan, Script, Statement, Visitor, once, said};
use crate::precursor_intros::{GRANTS, named_by_scope};
use crate::registries::species_classes::LeaderAges;
use crate::scripts::index::ParsedScript;
use crate::scripts::scope::{SAVES_TARGET, is_guard, keeps_scope};

/// The tag of the option that hires the leader a window offers, and of the one that turns them
/// away.
pub(crate) const HIRE: &str = "hire_leader";
const DISMISS: &str = "dismiss_leader";

/// The on_action of an empire whose ethics changed.
const ETHICS_CHANGED: &str = "on_country_ethos_changed";

/// The blocks of an event that run its effects.
const EFFECT_BLOCKS: [&str; 3] = ["immediate", "option", "after"];

/// The most events looked through for the one that made a leader another hires out.
const MAKERS: usize = 64;

/// The variable every new leader starts with, which the op writes itself.
const NEW_LEADER: &str = "leader_pending_negative_traits_unmodified";

/// What says how an option looks or whether it shows, or tells of what happens elsewhere.
const TOLD: [&str; 15] = [
    "ai_chance",
    "allow",
    "custom_tooltip",
    "default_hide_option",
    "exclusive_trigger",
    "hide_option_if_not_allowed",
    "is_dialog_only",
    "limit",
    "modifier",
    "name",
    "response_text",
    "sound",
    "tag",
    "tooltip",
    "trigger",
];

/// What hiring does that is about the offer and not the leader hired: its message, the counts
/// and the flags that run out which space the offers, and what clears the window's own leader
/// and targets away.
const OF_THE_OFFER: [&str; 7] = [
    "change_variable",
    "clear_global_event_target",
    "create_message",
    "kill_leader",
    "optimize_memory",
    "remove_global_flag",
    "set_timed_country_flag",
];

/// What puts a ship or an army away.
const PUTS_AWAY: [&str; 3] = ["delete_fleet", "delete_ship", "remove_army"];

/// What starts something that goes on after the hire.
const STARTS: [&str; 3] = [
    "begin_event_chain",
    "enable_special_project",
    "start_situation",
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

/// A species a script makes.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Species {
    pub class: Option<String>,
    pub portrait: Option<String>,
    pub name_list: Option<String>,
    pub traits: Vec<String>,
    immortal: bool,
    /// The [`At::branch`] it is made in.
    branch: usize,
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
    pub level: u32,
    pub gender: Option<String>,
    pub ethic: Option<String>,
    pub description: Option<String>,
    pub catch_phrase: Option<String>,
    pub immortal: bool,
    pub event_leader: bool,
    pub hide_age: bool,
    /// `None` when the script leaves it to the game.
    pub ages: Option<LeaderAges>,
    pub traits: Vec<String>,
    pub flags: Vec<String>,
    /// The global event target that names them.
    pub target: Option<String>,
    /// The [`At::branch`] they are made in.
    branch: usize,
    /// Something about them is rolled, or depends on a condition.
    pub unsure: bool,
    /// They are made in the empire itself, where a ship or an army was put away.
    in_turn: bool,
    /// What is set on them that nothing here reads, said as the script says it.
    left_out: Vec<String>,
    /// A variable is set on them.
    variables: bool,
}

impl Made {
    /// Whether `other` is this same leader, whatever branches the two are made in.
    fn alike(&self, other: &Self) -> bool {
        let unplaced = |made: &Self| {
            let mut made = made.clone();
            made.branch = 0;
            made.species
                .iter_mut()
                .for_each(|species| species.branch = 0);
            made
        };
        unplaced(self) == unplaced(other)
    }

    /// The class and portrait of each species they may be of, each once.
    pub fn looks(&self) -> Vec<(Option<&str>, Option<&str>)> {
        let mut looks = Vec::new();
        for species in &self.species {
            let look = (species.class.as_deref(), species.portrait.as_deref());
            if !looks.contains(&look) {
                looks.push(look);
            }
        }
        looks
    }
}

/// What the option that hires a leader does.
#[derive(Debug, Clone, Default)]
pub(crate) struct Hire {
    leader: Option<usize>,
    /// The event targets it takes a leader from that nothing followed so far has made.
    wanted: Vec<String>,
    /// It gives a ship, or puts the leader aboard one.
    pub ship: bool,
    /// It fires an event, but for one that only sets flags at once, or starts a chain, a
    /// situation or a project.
    pub story: bool,
    /// It sets a variable or adds a deposit.
    pub state: bool,
    pub global_flags: Vec<String>,
    country_flags: Vec<String>,
    /// What else it does, said as the script says it, each once.
    pub left_out: Vec<String>,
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

/// Every leader the option of an event tagged [`HIRE`] takes on, in the order of their files,
/// then every one who takes turns with a ship or an army.
pub(crate) fn offered(gd: &GameData) -> Vec<Offered> {
    let mut found = Vec::new();
    let mut walks = Walks::default();
    for file in gd.scripts.hire_files() {
        let Some(parsed) = gd.scripts.parsed(file) else {
            continue;
        };
        for event in parsed.root.children() {
            let src = &parsed.src;
            let hires = tagged(event, HIRE, src);
            let Some(id) = event.find("id", src).and_then(|id| id.scalar_str(src)) else {
                continue;
            };
            let wins = (gd.scripts.event(id))
                .is_some_and(|loc| loc.file == *file && event.span().range().contains(&loc.offset));
            if !wins || hires.is_empty() {
                continue;
            }
            let turned_away = turned_away(gd, &parsed, event);
            for option in hires {
                let Some((made, mut hire)) = hired(gd, &mut walks, &parsed, id, event, option)
                else {
                    continue;
                };
                let mut flags = turned_away.clone();
                for flag in hire.global_flags.drain(..) {
                    once(&mut flags, flag);
                }
                hire.global_flags = flags;
                found.push(Offered {
                    made,
                    hire,
                    takes_turns: false,
                    file: file.clone(),
                });
            }
        }
    }
    found.extend(taking_turns(gd));
    found
}

/// The leader flags the events of [`ETHICS_CHANGED`] look for: a leader with one of them loses
/// heart or leaves when the empire's ethics change.
pub(crate) fn flags_minding_ethics(gd: &GameData) -> HashSet<String> {
    let mut flags = HashSet::new();
    for id in gd.scripts.events_fired_by(ETHICS_CHANGED) {
        let Some(parsed) = (gd.scripts.event(id)).and_then(|loc| gd.scripts.parsed(&loc.file))
        else {
            continue;
        };
        let Some(event) = (gd.scripts.event(id)).and_then(|loc| parsed.at(loc.offset)) else {
            continue;
        };
        let script = script_of(gd, &parsed);
        walk::scan(&script, event, Some(&gd.scripts), &mut |statement| match (
            statement.key,
            statement.value,
        ) {
            ("NOT" | "NOR", _) => Scan::Skip,
            ("has_leader_flag", Some(flag)) => {
                flags.insert(flag.to_owned());
                Scan::Skip
            }
            _ => Scan::Enter,
        });
    }
    flags
}

/// What walking a whole event left, by event, for the events a hire's leader is looked for in.
type Walks = HashMap<String, World>;

/// Each `option` of `event` with `tag = <tag>`.
fn tagged<'n>(event: &'n Node, tag: &'n str, src: &'n [u8]) -> Vec<&'n Node> {
    let has = |option: &&Node| {
        let mut tags = option.find_all("tag", src);
        tags.any(|each| each.scalar_str(src) == Some(tag))
    };
    event.find_all("option", src).filter(has).collect()
}

fn script_of<'s>(gd: &GameData, parsed: &'s ParsedScript) -> Script<'s> {
    let names = Names::of_file(parsed.root.children(), &parsed.src, gd.variables.clone());
    Script::of_file(&parsed.src, names)
}

/// The global flags the options of `event` that turn the leader away take back, which the game
/// set as it offered them.
fn turned_away(gd: &GameData, parsed: &ParsedScript, event: &Node) -> Vec<String> {
    let script = script_of(gd, parsed);
    let mut flags = Vec::new();
    for option in tagged(event, DISMISS, &parsed.src) {
        walk::scan(&script, option, Some(&gd.scripts), &mut |statement| match (
            statement.key,
            statement.value,
        ) {
            ("remove_global_flag", Some(flag)) if !named_by_scope(flag) => {
                once(&mut flags, flag.to_owned());
                Scan::Skip
            }
            (key, _) if is_guard(key) => Scan::Skip,
            _ => Scan::Enter,
        });
    }
    flags
}

/// The leader `option` of event `id` hires, made in that event or in one it follows on.
fn hired(
    gd: &GameData,
    walks: &mut Walks,
    parsed: &ParsedScript,
    id: &str,
    event: &Node,
    option: &Node,
) -> Option<(Made, Hire)> {
    let script = script_of(gd, parsed);
    let run = |world: World| {
        let mut reader = Reader::new(gd, world);
        let at = At::of_event(event, &parsed.src);
        reader.blocks(&script, &at, event, &["immediate"]);
        reader.offered = reader.world.leaders.clone();
        reader.hire = Some(Hire::default());
        walk::block(&mut reader, &script, &at, option);
        reader.blocks(&script, &at, event, &["after"]);
        reader
    };
    let mut reader = run(World::default());
    if reader.hired().is_none() {
        let wanted = reader.hire.take()?.wanted;
        reader = run(maker(gd, walks, parsed, id, &wanted)?);
    }
    let made = reader.hired()?;
    let mut hire = reader.hire?;
    hire.state |= made.variables;
    for flag in &hire.country_flags {
        once(
            &mut hire.left_out,
            said("set_country_flag", Some(flag.as_str())),
        );
    }
    for line in &made.left_out {
        once(&mut hire.left_out, line.clone());
    }
    Some((made, hire))
}

/// What an event that makes the leader one of `wanted` names left: the events that lead to
/// event `id`, the nearest first, then those of its file that name the target, then any other
/// that does.
fn maker(
    gd: &GameData,
    walks: &mut Walks,
    parsed: &ParsedScript,
    id: &str,
    wanted: &[String],
) -> Option<World> {
    let mut makes = |event: &str| {
        let world = walks
            .entry(event.to_owned())
            .or_insert_with(|| whole_event(gd, event).unwrap_or_default());
        let named = |target: &String| matches!(world.targets.get(target), Some(Thing::Leader(_)));
        wanted.iter().any(named).then(|| world.clone())
    };
    let mut seen = HashSet::from([id.to_owned()]);
    let mut next = VecDeque::from([id.to_owned()]);
    while let Some(event) = next.pop_front() {
        for caller in gd.scripts.callers_of(&event) {
            if seen.len() < MAKERS && seen.insert(caller.clone()) {
                if let Some(world) = makes(caller) {
                    return Some(world);
                }
                next.push_back(caller.clone());
            }
        }
    }
    let src = &parsed.src;
    let names_one = |event: &&Node| {
        let text = String::from_utf8_lossy(&src[event.span().range()]);
        wanted.iter().any(|target| text.contains(target.as_str()))
    };
    let in_file = parsed.root.children().iter();
    let in_file = in_file
        .filter(names_one)
        .filter_map(|event| event.find("id", src)?.scalar_str(src));
    let elsewhere = wanted
        .iter()
        .flat_map(|target| gd.scripts.references(target))
        .map(|site| site.owner.as_str());
    in_file.chain(elsewhere).take(MAKERS).find_map(&mut makes)
}

/// What every block of event `id` leaves.
fn whole_event(gd: &GameData, id: &str) -> Option<World> {
    let found = gd.scripts.event(id)?;
    let parsed = gd.scripts.parsed(&found.file)?;
    let event = parsed.at(found.offset)?;
    let mut reader = Reader::new(gd, World::default());
    let at = At::of_event(event, &parsed.src);
    reader.blocks(&script_of(gd, &parsed), &at, event, &EFFECT_BLOCKS);
    Some(reader.world)
}

/// The leaders the scripted effects make as they put a ship or an army away.
fn taking_turns(gd: &GameData) -> Vec<Offered> {
    let mut found = Vec::new();
    for effect in gd.scripts.effects() {
        let mut makes = Vec::new();
        find_deep(&effect.node, "create_leader", &effect.src, &mut makes);
        if makes.is_empty() {
            continue;
        }
        let mut reader = Reader::new(gd, World::default());
        let at = At {
            scope: Scope::Empire,
            root: Scope::Empire,
            branch: 0,
        };
        walk::block(&mut reader, &Script::of_def(effect), &at, &effect.node);
        let made = reader.world.leaders.into_iter();
        found.extend(made.filter(|made| made.in_turn).map(|made| Offered {
            made,
            hire: Hire::default(),
            takes_turns: true,
            file: effect.file.clone(),
        }));
    }
    found
}

/// What an event target names.
#[derive(Debug, Clone, PartialEq)]
enum Thing {
    Species(Vec<usize>),
    Leader(usize),
}

/// What the statements read so far have made.
#[derive(Debug, Clone, Default)]
struct World {
    species: Vec<Species>,
    leaders: Vec<Made>,
    targets: HashMap<String, Thing>,
    last_species: Vec<usize>,
    last_leader: Option<usize>,
    /// How many branches were walked.
    branches: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Scope {
    /// The empire the event is for.
    Empire,
    Species(usize),
    Leader(usize),
    Other,
}

#[derive(Debug, Clone, Copy)]
struct At {
    scope: Scope,
    /// The event's own scope.
    root: Scope,
    /// The branch it stands in, each numbered as it is met; 0 outside any, where a statement
    /// runs whatever the game holds.
    branch: usize,
}

impl At {
    fn of_event(event: &Node, src: &[u8]) -> Self {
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

    fn within(self, scope: Scope) -> Self {
        Self { scope, ..self }
    }

    fn conditional(self) -> bool {
        self.branch != 0
    }

    /// Whether what stands here may not happen to something made in branch `made`.
    fn conditional_for(self, made: usize) -> bool {
        self.conditional() && self.branch != made
    }
}

struct Reader<'a> {
    gd: &'a GameData,
    world: World,
    /// What the option being walked does; `None` in the blocks that make the leader.
    hire: Option<Hire>,
    /// The leaders made as they stood before that option.
    offered: Vec<Made>,
    /// A ship or an army was put away.
    put_away: bool,
}

/// A key or a name the script gives outright, `None` for one rolled or worked out as it runs.
fn fixed(value: Option<String>) -> Option<String> {
    value.filter(|text| {
        !text.is_empty()
            && text != "random"
            && !text.starts_with("random_")
            && !named_by_scope(text)
    })
}

/// The event target `value` names, as `event_target:name`.
fn target_name(value: &str) -> Option<&str> {
    value.strip_prefix("event_target:").filter(|name| {
        let name = name.trim_end_matches('?');
        !name.is_empty() && !name.contains('.')
    })
}

impl<'a> Reader<'a> {
    fn new(gd: &'a GameData, world: World) -> Self {
        Self {
            gd,
            world,
            hire: None,
            offered: Vec::new(),
            put_away: false,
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

    fn blocks(&mut self, script: &Script<'_>, at: &At, event: &Node, blocks: &[&str]) {
        for block in blocks {
            for effects in event.find_all(block, script.src()) {
                walk::block(self, script, at, effects);
            }
        }
    }

    /// The leader hired, unsure when the same event makes another under the same name for some
    /// games.
    fn hired(&self) -> Option<Made> {
        let index = self.hire.as_ref()?.leader?;
        let mut made = self.world.leaders[index].clone();
        if let Some(offered) = self.offered.get(index) {
            let others = self.offered.iter();
            for other in others.filter(|other| other.name == offered.name && !other.alike(offered))
            {
                made.unsure = true;
                made.species.extend(other.species.iter().cloned());
            }
        }
        Some(made)
    }

    /// The scope `key` leads to, `None` when it names none.
    fn scope_of(&self, at: &At, key: &str) -> Option<Scope> {
        let key = key.trim_end_matches('?');
        if let Some(target) = target_name(key) {
            return Some(match self.world.targets.get(target) {
                Some(Thing::Leader(leader)) => Scope::Leader(*leader),
                Some(Thing::Species(species)) => species
                    .last()
                    .map_or(Scope::Other, |last| Scope::Species(*last)),
                None => Scope::Other,
            });
        }
        let lower = key.to_ascii_lowercase();
        Some(match lower.as_str() {
            "this" => at.scope,
            "root" => at.root,
            "root.owner" => Scope::Empire,
            "owner" if at.scope != Scope::Other || at.root == Scope::Other => Scope::Empire,
            "last_created_leader" => (self.world.last_leader).map_or(Scope::Other, Scope::Leader),
            "last_created_species" => {
                let last = self.world.last_species.last();
                last.map_or(Scope::Other, |last| Scope::Species(*last))
            }
            _ if SCOPES.contains(&lower.as_str())
                || lower.contains(['.', ':'])
                || ["random_", "every_", "ordered_", "last_created_"]
                    .iter()
                    .any(|start| lower.starts_with(start)) =>
            {
                Scope::Other
            }
            _ => return None,
        })
    }

    fn create_species(&mut self, script: &Script<'_>, at: &At, node: &Node) {
        let mut made = Species {
            branch: at.branch,
            ..Species::default()
        };
        let mut effect = None;
        for (key, value, child) in fields(script, node) {
            match key.as_str() {
                // A class to roll is kept as written, for a normal one to be taken instead.
                "class" => made.class = value.filter(|class| !named_by_scope(class)),
                "portrait" => made.portrait = fixed(value),
                "name_list" | "namelist" => made.name_list = fixed(value),
                "immortal" => made.immortal = value.as_deref() == Some("yes"),
                "traits" => {
                    made.traits = fields(script, child)
                        .into_iter()
                        .filter(|(key, ..)| key.is_empty() || key == "trait")
                        .filter_map(|(_, value, _)| fixed(value))
                        .collect();
                }
                "effect" => effect = Some(child),
                _ => {}
            }
        }
        let index = self.world.species.len();
        self.world.species.push(made);
        if !at.conditional() {
            self.world.last_species.clear();
        }
        self.world.last_species.push(index);
        if let Some(effect) = effect {
            walk::block(self, script, &at.within(Scope::Species(index)), effect);
        }
    }

    /// The leader `create_leader` makes, by its place among those made.
    fn create_leader(&mut self, script: &Script<'_>, at: &At, node: &Node) -> usize {
        let mut made = Made {
            level: 1,
            branch: at.branch,
            in_turn: self.put_away && at.scope == Scope::Empire,
            ..Made::default()
        };
        let mut rolled = true;
        let mut hide_age = None;
        let mut effect = None;
        let mut ages = (None, None);
        for (key, value, child) in fields(script, node) {
            let number = || Some(whole(script.number_of(value.as_deref()?)?));
            let yes = value.as_deref() == Some("yes");
            match key.as_str() {
                "name" => made.name = fixed(value),
                "class" => made.class = fixed(value),
                "tier" => made.tier = fixed(value),
                "species" => {
                    let indices = self.species_of(at, value.as_deref().unwrap_or_default());
                    made.species = indices
                        .iter()
                        .map(|index| self.world.species[*index].clone())
                        .collect();
                }
                "skill" => made.level = number().unwrap_or(made.level),
                "gender" => made.gender = fixed(value),
                "background_ethic" => made.ethic = fixed(value),
                "custom_description" => made.description = fixed(value),
                "custom_catch_phrase" => made.catch_phrase = fixed(value),
                "immortal" => made.immortal = yes,
                "event_leader" => made.event_leader = yes,
                "hide_age" => hide_age = value,
                "randomize_traits" => rolled = value.as_deref() != Some("no"),
                "set_age" => ages = (number(), number()),
                "leader_age_min" => ages.0 = number(),
                "leader_age_max" => ages.1 = number(),
                "traits" => {
                    for (_, value, _) in fields(script, child) {
                        match fixed(value) {
                            Some(key) => once(&mut made.traits, key),
                            None => made.unsure = true,
                        }
                    }
                }
                "effect" => effect = Some(child),
                _ => {}
            }
        }
        if let (Some(min), Some(max)) = ages {
            made.ages = Some(LeaderAges { min, max });
        }
        made.unsure |= rolled;
        made.immortal |= made.species.iter().any(|species| species.immortal);
        made.hide_age = match hide_age.as_deref() {
            Some("yes") => true,
            None | Some("no") => false,
            // A default may name another parameter: `$HIDEAGE|IMMORTAL$`.
            Some(name) => script.param(name) == Some("yes"),
        };
        let index = self.world.leaders.len();
        self.world.leaders.push(made);
        self.world.last_leader = Some(index);
        if let Some(effect) = effect {
            walk::block(self, script, &at.within(Scope::Leader(index)), effect);
        }
        index
    }

    /// The species `species` of a `create_leader` names, none when no script followed made it.
    /// Of several, one made in the branch the leader is made in is the one.
    fn species_of(&self, at: &At, name: &str) -> Vec<usize> {
        let world = &self.world;
        let species = match target_name(name).and_then(|target| world.targets.get(target)) {
            Some(Thing::Species(species)) => species,
            _ if name == "last_created_species" => &world.last_species,
            _ => return Vec::new(),
        };
        let here = |index: &&usize| world.species[**index].branch == at.branch;
        match species.iter().rev().find(here) {
            Some(own) => vec![*own],
            None => species.clone(),
        }
    }

    /// `clone_leader`: the leader hired is a copy of the one the event target names, whom the
    /// target of the copy no longer names.
    fn clone_leader(&mut self, script: &Script<'_>, at: &At, node: &Node) {
        let target = script.field(node, "target").unwrap_or_default();
        let Some(leader) = self.leader_named(&target) else {
            return;
        };
        let made = &mut self.world.leaders[leader];
        made.target = None;
        if let Some(tier) = fixed(script.field(node, "tier")) {
            made.tier = Some(tier);
        }
        self.world.last_leader = Some(leader);
        self.hires(leader);
        if let Some(effect) = node.find("effect", script.src()) {
            walk::block(self, script, &at.within(Scope::Leader(leader)), effect);
        }
    }

    /// The leader `value` names by event target, which is noted as wanted when nothing followed
    /// made them.
    fn leader_named(&mut self, value: &str) -> Option<usize> {
        let target = target_name(value)?;
        match self.world.targets.get(target) {
            Some(Thing::Leader(leader)) => Some(*leader),
            Some(Thing::Species(_)) => None,
            None => {
                if let Some(hire) = &mut self.hire {
                    once(&mut hire.wanted, target.to_owned());
                }
                None
            }
        }
    }

    fn hires(&mut self, leader: usize) {
        if let Some(hire) = &mut self.hire {
            hire.leader.get_or_insert(leader);
        }
    }

    fn save_target(&mut self, at: &At, key: &str, name: String) {
        let thing = match at.scope {
            Scope::Leader(leader) => {
                if key == SAVES_TARGET[0] {
                    self.world.leaders[leader].target = Some(name.clone());
                }
                Thing::Leader(leader)
            }
            Scope::Species(species) => {
                let mut all = vec![species];
                if let (true, Some(Thing::Species(held))) =
                    (at.conditional(), self.world.targets.get(&name))
                {
                    all.splice(0..0, held.iter().copied());
                }
                Thing::Species(all)
            }
            _ => return,
        };
        self.world.targets.insert(name, thing);
    }

    /// Read what `key` does to leader `leader`; `false` when nothing here knows it.
    fn on_leader(
        &mut self,
        script: &Script<'_>,
        at: &At,
        leader: usize,
        statement: &Statement<'_>,
    ) -> bool {
        let Statement { key, value, node } = *statement;
        let hiring = self.hire.is_some();
        let made = &mut self.world.leaders[leader];
        let sure = !at.conditional_for(made.branch);
        let fixed = fixed(value.map(str::to_owned));
        let number = || Some(whole(script.number_of(value?)?));
        match key {
            "add_trait" => {
                let key = match value {
                    Some(_) => fixed,
                    None => self::fixed(script.field(node, "trait")),
                };
                match key {
                    Some(key) if made.traits.contains(&key) => {}
                    Some(key) if sure => made.traits.push(key),
                    _ => made.unsure = true,
                }
            }
            "remove_trait" if sure => {
                made.traits.retain(|held| Some(held.as_str()) != value);
            }
            "set_age" if sure => {
                made.ages = number().map(|age| LeaderAges { min: age, max: age });
            }
            "set_skill" if sure => made.level = number().unwrap_or(made.level),
            "add_skill" if sure => made.level += number().unwrap_or(0),
            "set_immortal" if sure => made.immortal = value == Some("yes"),
            "remove_all_traits" if sure => made.traits.clear(),
            "change_leader_portrait" if sure => {
                for species in &mut made.species {
                    species.portrait.clone_from(&fixed);
                }
            }
            "set_gender" if sure => made.gender = fixed,
            "set_name" if sure => made.name = fixed,
            "change_leader_class" if sure => made.class = fixed,
            "change_background_ethic" if sure => made.ethic = fixed,
            "remove_trait"
            | "remove_all_traits"
            | "set_age"
            | "set_skill"
            | "add_skill"
            | "set_immortal"
            | "set_gender"
            | "set_name"
            | "change_leader_class"
            | "change_leader_portrait"
            | "change_background_ethic" => made.unsure = true,
            "set_leader_flag" => match fixed {
                Some(flag) if sure => once(&mut made.flags, flag),
                _ => return false,
            },
            "remove_leader_flag" => made.flags.retain(|held| Some(held.as_str()) != value),
            "set_variable" => {
                if script.field(node, "which").as_deref() != Some(NEW_LEADER) {
                    made.variables = true;
                }
            }
            "set_owner" => {
                if hiring {
                    self.hires(leader);
                }
            }
            "exile_leader_as" => {
                if let Some(name) = fixed {
                    self.world.targets.insert(name, Thing::Leader(leader));
                }
            }
            _ => return false,
        }
        true
    }

    /// Read what `key` does as the leader is hired, wherever it stands; `false` when nothing
    /// here knows it.
    fn on_hire(
        &mut self,
        script: &Script<'_>,
        at: &At,
        statement: &Statement<'_>,
        hire: &mut Hire,
    ) -> bool {
        let Statement { key, value, node } = *statement;
        let plain = value.filter(|flag| !named_by_scope(flag));
        match key {
            "create_fleet" | "create_ship" => {
                hire.ship = true;
            }
            "add_deposit" => hire.state = true,
            "set_variable" if at.scope == Scope::Empire => hire.state = true,
            "set_global_flag" => match plain {
                Some(flag) => once(&mut hire.global_flags, flag.to_owned()),
                None => return false,
            },
            "set_country_flag" if at.scope == Scope::Empire => match plain {
                Some(flag) => once(&mut hire.country_flags, flag.to_owned()),
                None => return false,
            },
            "remove_country_flag" => hire
                .country_flags
                .retain(|held| Some(held.as_str()) != value),
            _ if STARTS.contains(&key) => hire.story = true,
            _ if key.ends_with("_event") => {
                let id = script
                    .field(node, "id")
                    .or_else(|| value.map(str::to_owned));
                let later = script.field(node, "days").is_some();
                hire.story |= id.is_some_and(|id| later || !self.only_flags(&id));
            }
            _ if GRANTS.contains(&key) || OF_THE_OFFER.contains(&key) => {}
            _ => return false,
        }
        true
    }

    /// Whether event `id` does nothing but set flags on empires, unseen; an event no script
    /// defines does nothing at all.
    fn only_flags(&self, id: &str) -> bool {
        let scripts = &self.gd.scripts;
        let Some(loc) = scripts.event(id) else {
            return true;
        };
        let Some(parsed) = scripts.parsed(&loc.file) else {
            return false;
        };
        let Some(event) = parsed.at(loc.offset) else {
            return false;
        };
        let hidden = event.find("hide_window", &parsed.src);
        let mut only = hidden.and_then(|n| n.scalar_str(&parsed.src)) == Some("yes");
        let script = script_of(self.gd, &parsed);
        for block in EFFECT_BLOCKS {
            for effects in event.find_all(block, &parsed.src) {
                walk::scan(&script, effects, Some(scripts), &mut |statement| {
                    let key = statement.key;
                    match key {
                        "set_country_flag" | "remove_country_flag" => Scan::Skip,
                        _ if is_guard(key) => Scan::Skip,
                        _ if keeps_scope(key)
                            || SCOPES.contains(&key.trim_end_matches('?'))
                            || scripts.effect(key).is_some() =>
                        {
                            Scan::Enter
                        }
                        _ => {
                            only = false;
                            Scan::Stop
                        }
                    }
                });
            }
        }
        only
    }

    fn leave_out(&mut self, at: &At, key: &str, value: Option<&str>) {
        let mut line = said(key, value);
        let conditional = match (&self.hire, at.scope) {
            (None, Scope::Leader(leader)) => at.conditional_for(self.world.leaders[leader].branch),
            _ => at.conditional(),
        };
        if conditional {
            line.push_str(" behind a condition");
        }
        match (&mut self.hire, at.scope) {
            (Some(hire), _) => once(&mut hire.left_out, line),
            (None, Scope::Leader(leader)) => {
                once(&mut self.world.leaders[leader].left_out, line);
            }
            _ => {}
        }
    }
}

/// Each statement of `node` its parameter blocks keep: its key, empty for a bare value, and its
/// value, `None` for a block.
fn fields<'n>(script: &Script<'_>, node: &'n Node) -> Vec<(String, Option<String>, &'n Node)> {
    script
        .children(node)
        .into_iter()
        .map(|kept| {
            let key = script.key(kept.node).unwrap_or_default().into_owned();
            let value = script.kept_value(&kept).map(|value| value.into_owned());
            (key, value, kept.node)
        })
        .collect()
}

impl Visitor for Reader<'_> {
    type At = At;
    type Chain = ();

    fn branch(&mut self, script: &Script<'_>, at: &At, _: Branch, node: &Node, _: &mut ()) -> Flow {
        let at = self.sometimes(at);
        walk::block(self, script, &at, node);
        Flow::Go
    }

    fn statement(&mut self, script: &Script<'_>, at: &At, statement: Statement<'_>) -> Flow {
        let Statement { key, value, node } = statement;
        match key {
            "hidden_effect" => {
                walk::block(self, script, at, node);
            }
            "random_list" | "locked_random_list" | "random" | "while" => {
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
            _ if TOLD.contains(&key) => {}
            // One case of a random list.
            _ if key.parse::<f64>().is_ok() => {
                let at = self.sometimes(at);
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
        let Statement { key, value, node } = *statement;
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
        if let Some(scope) = self.scope_of(at, key) {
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
        let scripts = Arc::clone(&self.gd.scripts);
        if walk::follow(self, &scripts, script, at, key, node) {
            return;
        }
        self.leave_out(at, key, value);
    }
}
